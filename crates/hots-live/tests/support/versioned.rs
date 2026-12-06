//! An encoder for Blizzard's "versioned" serialization, the inverse of
//! `hots_live::format::versioned::Reader`, and a generator of values to encode.

use std::collections::BTreeMap;

use bolero::{Driver, TypeGenerator, ValueGenerator};
use hots_live::format::versioned::Value;

/// Values nested deeper than this are not generated: a few levels already reach every
/// branch of the decoder, and deep trees only make shrinking slow.
const MAX_GENERATED_DEPTH: usize = 4;

/// One value of the versioned format, with the exact encoding to write it in.
#[derive(Debug, Clone)]
pub(crate) enum Node {
    Array(Vec<Node>),
    /// A bit string: `bits` bits, stored in `bytes.len() == bits.div_ceil(8)` bytes.
    Bits {
        bits: usize,
        bytes: Vec<u8>,
    },
    Blob(Vec<u8>),
    Choice(i64, Box<Node>),
    Optional(Option<Box<Node>>),
    /// Fields in stream order; a repeated id is allowed, the last one wins.
    Struct(Vec<(i64, Node)>),
    /// Tag 0x06: one byte.
    Byte(u8),
    /// Tag 0x07: four little-endian bytes.
    U32(u32),
    /// Tag 0x08: eight little-endian bytes, read back as the same 64 bits.
    U64(u64),
    /// Tag 0x09: a zig-zag variable-length integer.
    Vint(i64),
}

impl Node {
    /// Appends this value, type tag first, to `out`.
    pub(crate) fn encode(&self, out: &mut Vec<u8>) {
        match self {
            Self::Array(items) => {
                out.push(0x00);
                vint(len(items.len()), out);
                for item in items {
                    item.encode(out);
                }
            }
            Self::Bits { bits, bytes } => {
                out.push(0x01);
                vint(len(*bits), out);
                out.extend_from_slice(bytes);
            }
            Self::Blob(bytes) => {
                out.push(0x02);
                vint(len(bytes.len()), out);
                out.extend_from_slice(bytes);
            }
            Self::Choice(index, value) => {
                out.push(0x03);
                vint(*index, out);
                value.encode(out);
            }
            Self::Optional(value) => {
                out.push(0x04);
                match value {
                    Some(value) => {
                        out.push(1);
                        value.encode(out);
                    }
                    None => out.push(0),
                }
            }
            Self::Struct(fields) => {
                out.push(0x05);
                vint(len(fields.len()), out);
                for (id, value) in fields {
                    vint(*id, out);
                    value.encode(out);
                }
            }
            Self::Byte(value) => out.extend([0x06, *value]),
            Self::U32(value) => {
                out.push(0x07);
                out.extend(value.to_le_bytes());
            }
            Self::U64(value) => {
                out.push(0x08);
                out.extend(value.to_le_bytes());
            }
            Self::Vint(value) => {
                out.push(0x09);
                vint(*value, out);
            }
        }
    }

    /// This value's bytes.
    pub(crate) fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        self.encode(&mut out);
        out
    }

    /// What a correct decoder reads back.
    pub(crate) fn expected(&self) -> Value {
        match self {
            Self::Array(items) => Value::Array(items.iter().map(Self::expected).collect()),
            Self::Bits { bytes, .. } => Value::Bits(bytes.clone()),
            Self::Blob(bytes) => Value::Blob(bytes.clone()),
            Self::Choice(index, value) => Value::Choice(*index, Box::new(value.expected())),
            Self::Optional(value) => {
                Value::Optional(value.as_ref().map(|value| Box::new(value.expected())))
            }
            Self::Struct(fields) => Value::Struct(
                fields
                    .iter()
                    .map(|(id, value)| (*id, value.expected()))
                    .collect::<BTreeMap<_, _>>(),
            ),
            Self::Byte(value) => Value::Int(i64::from(*value)),
            Self::U32(value) => Value::Int(i64::from(*value)),
            Self::U64(value) => Value::Int(value.cast_signed()),
            Self::Vint(value) => Value::Int(*value),
        }
    }

    fn generate_at<D: Driver>(driver: &mut D, depth: usize) -> Option<Self> {
        let kinds = if depth >= MAX_GENERATED_DEPTH { 6 } else { 10 };
        Some(match (0u8..kinds).generate(driver)? {
            0 => Self::Byte(driver.produce::<u8>()?),
            1 => Self::U32(driver.produce::<u32>()?),
            2 => Self::U64(driver.produce::<u64>()?),
            3 => Self::Vint(driver.produce::<i64>()?),
            4 => Self::Blob(short_bytes(driver)?),
            5 => {
                let bytes = short_bytes(driver)?;
                let full = bytes.len() * 8;
                // Any bit count whose bytes are exactly these.
                let bits = (full.saturating_sub(7)..=full).generate(driver)?;
                Self::Bits { bits, bytes }
            }
            6 => Self::Array(children(driver, depth)?),
            7 => Self::Choice(
                driver.produce::<i64>()?,
                Box::new(Self::generate_at(driver, depth + 1)?),
            ),
            8 => Self::Optional(if driver.produce::<bool>()? {
                Some(Box::new(Self::generate_at(driver, depth + 1)?))
            } else {
                None
            }),
            _ => Self::Struct(
                children(driver, depth)?
                    .into_iter()
                    .map(|child| Some((field_id(driver)?, child)))
                    .collect::<Option<_>>()?,
            ),
        })
    }
}

impl TypeGenerator for Node {
    fn generate<D: Driver>(driver: &mut D) -> Option<Self> {
        Self::generate_at(driver, 0)
    }
}

/// Field ids: mostly small, so repeats (the last one wins) are common.
fn field_id<D: Driver>(driver: &mut D) -> Option<i64> {
    if driver.produce::<bool>()? {
        (0i64..4).generate(driver)
    } else {
        driver.produce::<i64>()
    }
}

fn short_bytes<D: Driver>(driver: &mut D) -> Option<Vec<u8>> {
    bolero::produce::<Vec<u8>>()
        .with()
        .len(0usize..=8)
        .generate(driver)
}

fn children<D: Driver>(driver: &mut D, depth: usize) -> Option<Vec<Node>> {
    (0..(0usize..=3).generate(driver)?)
        .map(|_| Node::generate_at(driver, depth + 1))
        .collect()
}

fn len(n: usize) -> i64 {
    i64::try_from(n).unwrap_or(i64::MAX)
}

/// Zig-zag, then seven bits a byte, low first, with a continuation bit.
fn vint(value: i64, out: &mut Vec<u8>) {
    let mut raw = (value.wrapping_shl(1) ^ (value >> 63)).cast_unsigned();
    loop {
        let low = u8::try_from(raw & 0x7F).unwrap_or_default();
        raw >>= 7;
        if raw == 0 {
            out.push(low);
            return;
        }
        out.push(low | 0x80);
    }
}
