//! Blizzard's "versioned" serialization: self-describing values, each prefixed with a
//! type tag, so they decode without knowing the protocol build.
//! `replay.tracker.events` is a stream of them; so are `replay.details` and the
//! `save.details` of a rejoin save.

use std::collections::BTreeMap;

/// One decoded value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// A list of values.
    Array(Vec<Value>),
    /// A bit string, its bits packed into bytes.
    Bits(Vec<u8>),
    /// A byte string; text, mostly.
    Blob(Vec<u8>),
    /// One alternative of a choice, by its index.
    Choice(i64, Box<Value>),
    /// A value that may be absent.
    Optional(Option<Box<Value>>),
    /// Fields by id.
    Struct(BTreeMap<i64, Value>),
    /// An integer, whatever width it was stored in.
    Int(i64),
}

/// Values nest deeper than this only in a corrupt or hostile stream; the limit keeps the
/// recursive decoder off the end of the stack.
const MAX_DEPTH: usize = 64;

/// Why bytes did not decode as a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum DecodeError {
    /// The bytes end inside a value. All of them were valid, so more bytes may finish
    /// it: a file that is still being written ends like this.
    #[error("the versioned stream ends inside a value")]
    Truncated,
    /// The bytes are not a versioned value, whatever follows them.
    #[error("malformed versioned stream at byte {at}: {problem}")]
    Malformed {
        /// Where the offending item starts.
        at: usize,
        /// What is wrong with it.
        problem: Problem,
    },
}

/// What makes a stream malformed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Problem {
    /// A type tag the format does not have.
    #[error("unknown type tag {0:#04x}")]
    UnknownTag(u8),
    /// A variable-length integer that does not end within 64 bits.
    #[error("an integer longer than 64 bits")]
    IntegerTooLong,
    /// A length or count below zero.
    #[error("a negative count {0}")]
    NegativeCount(i64),
    /// Values nested deeper than any real file nests them.
    #[error("values nested deeper than {MAX_DEPTH}")]
    TooDeep,
}

fn malformed(at: usize, problem: Problem) -> DecodeError {
    DecodeError::Malformed { at, problem }
}

/// Reads values one after another from a byte slice.
///
/// ```
/// use hots_live::format::versioned::{DecodeError, Reader, Value};
///
/// // A one-byte integer (tag 0x06), then the start of a blob that has not arrived yet.
/// let mut reader = Reader::new(&[0x06, 42, 0x02, 0x08]);
/// assert_eq!(reader.parse(), Ok(Value::Int(42)));
/// assert_eq!(reader.position(), 2);
/// assert_eq!(reader.parse(), Err(DecodeError::Truncated));
/// ```
#[derive(Debug, Clone)]
pub struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
    depth: usize,
}

impl<'a> Reader<'a> {
    /// A reader at the start of `data`.
    #[must_use]
    pub fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            pos: 0,
            depth: 0,
        }
    }

    /// How many bytes have been read. After a successful [`parse`](Self::parse) this is
    /// where the next value starts; after an error it is somewhere inside the bad value.
    #[must_use]
    pub fn position(&self) -> usize {
        self.pos
    }

    /// Decodes the next value.
    ///
    /// # Errors
    ///
    /// [`DecodeError::Truncated`] when the bytes end inside the value,
    /// [`DecodeError::Malformed`] when they cannot be one.
    pub fn parse(&mut self) -> Result<Value, DecodeError> {
        if self.depth >= MAX_DEPTH {
            return Err(malformed(self.pos, Problem::TooDeep));
        }
        self.depth += 1;
        let value = self.parse_value();
        self.depth -= 1;
        value
    }

    fn parse_value(&mut self) -> Result<Value, DecodeError> {
        let at = self.pos;
        match self.byte()? {
            0x00 => {
                let n = self.count(1)?;
                let mut items = Vec::with_capacity(n);
                for _ in 0..n {
                    items.push(self.parse()?);
                }
                Ok(Value::Array(items))
            }
            0x01 => {
                let bits = self.count(8)?;
                Ok(Value::Bits(self.take(bits.div_ceil(8))?.to_vec()))
            }
            0x02 => {
                let n = self.count(1)?;
                Ok(Value::Blob(self.take(n)?.to_vec()))
            }
            0x03 => {
                let index = self.vint()?;
                Ok(Value::Choice(index, Box::new(self.parse()?)))
            }
            0x04 => Ok(Value::Optional(if self.byte()? == 0 {
                None
            } else {
                Some(Box::new(self.parse()?))
            })),
            0x05 => {
                let n = self.count(1)?;
                let mut fields = BTreeMap::new();
                for _ in 0..n {
                    let id = self.vint()?;
                    fields.insert(id, self.parse()?);
                }
                Ok(Value::Struct(fields))
            }
            0x06 => Ok(Value::Int(i64::from(self.byte()?))),
            0x07 => Ok(Value::Int(i64::from(u32::from_le_bytes(self.array()?)))),
            0x08 => Ok(Value::Int(u64::from_le_bytes(self.array()?).cast_signed())),
            0x09 => Ok(Value::Int(self.vint()?)),
            tag => Err(malformed(at, Problem::UnknownTag(tag))),
        }
    }

    fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.pos)
    }

    fn byte(&mut self) -> Result<u8, DecodeError> {
        let [byte] = self.array()?;
        Ok(byte)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], DecodeError> {
        let bytes = self
            .data
            .get(self.pos..)
            .and_then(<[u8]>::first_chunk::<N>)
            .ok_or(DecodeError::Truncated)?;
        self.pos += N;
        Ok(*bytes)
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], DecodeError> {
        let bytes = self
            .data
            .get(self.pos..)
            .and_then(|rest| rest.get(..n))
            .ok_or(DecodeError::Truncated)?;
        self.pos += n;
        Ok(bytes)
    }

    /// A length or count. More items than `per_byte` times the bytes left cannot fit, as
    /// each takes at least `1 / per_byte` of a byte: the stream ends before they do.
    /// Checked before anything is allocated for them.
    fn count(&mut self, per_byte: usize) -> Result<usize, DecodeError> {
        let at = self.pos;
        let n = self.vint()?;
        let n = usize::try_from(n).map_err(|_| malformed(at, Problem::NegativeCount(n)))?;
        if n > self.remaining().saturating_mul(per_byte) {
            return Err(DecodeError::Truncated);
        }
        Ok(n)
    }

    /// A zig-zag encoded integer, seven bits a byte, low first, with a continuation bit.
    fn vint(&mut self) -> Result<i64, DecodeError> {
        let at = self.pos;
        let mut raw: u64 = 0;
        let mut shift = 0;
        loop {
            if shift >= u64::BITS {
                return Err(malformed(at, Problem::IntegerTooLong));
            }
            let byte = self.byte()?;
            raw |= u64::from(byte & 0x7F) << shift;
            shift += 7;
            if byte & 0x80 == 0 {
                break;
            }
        }
        Ok((raw >> 1).cast_signed() ^ -(raw & 1).cast_signed())
    }
}

impl Value {
    /// The value inside any number of present-optional wrappers, which Blizzard uses
    /// liberally (e.g. an optional array of players); `None` if one is absent.
    fn present(&self) -> Option<&Self> {
        let mut value = self;
        while let Self::Optional(inner) = value {
            value = inner.as_deref()?;
        }
        Some(value)
    }

    /// Field `id` of a struct.
    #[must_use]
    pub fn field(&self, id: i64) -> Option<&Self> {
        match self.present()? {
            Self::Struct(fields) => fields.get(&id),
            _ => None,
        }
    }

    /// An integer.
    #[must_use]
    pub fn as_int(&self) -> Option<i64> {
        match self.present()? {
            Self::Int(value) => Some(*value),
            _ => None,
        }
    }

    /// The items of an array.
    #[must_use]
    pub fn as_array(&self) -> Option<&[Self]> {
        match self.present()? {
            Self::Array(items) => Some(items),
            _ => None,
        }
    }

    /// The bytes of a blob.
    #[must_use]
    pub fn as_blob(&self) -> Option<&[u8]> {
        match self.present()? {
            Self::Blob(bytes) => Some(bytes),
            _ => None,
        }
    }

    /// A blob that is UTF-8 text.
    #[must_use]
    pub fn as_str(&self) -> Option<&str> {
        std::str::from_utf8(self.as_blob()?).ok()
    }
}
