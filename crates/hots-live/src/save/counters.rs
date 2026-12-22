//! `save.ioSync34`: the pool of the behaviors on the match's units, and the token
//! counters among them, which count what a quest asks for.
//!
//! The pool is a `u32` number of slots in use, a `u32` capacity, then the slots in order.
//! A slot that was given back is 8 bytes; one in use is a behavior: 71 bytes that every
//! class has and then its class's own, of a length the file does not tell, so the next
//! slot is found by its number. After the last slot comes other state of the match.
//!
//! What a counter counts is not in the file, only the index of its type among the
//! behaviors the game loaded, which moves with every patch. But the game adds a talent's
//! counters in the game loop after the pick, and a hero's own in the loop after the hero
//! appears, so when and whose tell where a counter comes from.

use std::collections::BTreeMap;

use serde::{Serialize, Serializer};

use crate::format::mpq::{Archive, MpqError};
use crate::player::PlayerId;
use crate::tracker::GameLoop;

/// The file's name in the archive.
const FILE: &str = "save.ioSync34";
/// The number of slots in use and the capacity.
const HEADER_LEN: usize = 8;
/// The length of a slot that was given back.
const FREE_LEN: usize = 8;
/// What every class of behavior has: the shortest a slot in use can be.
const COMMON_LEN: usize = 0x47;
/// The length of a token counter.
const COUNTER_LEN: usize = 90;
/// No slot, as a link.
const NOWHERE: u16 = 0xFFFF;
/// The bits of a 20.12 fixed-point number after the point.
const FRACTION_BITS: u32 = 12;

/// Offsets into a slot in use.
mod at {
    pub(super) const TAG: usize = 2;
    pub(super) const KIND: usize = 8;
    pub(super) const ADDED: usize = 10;
    pub(super) const KIND_AGAIN: usize = 0x31;
    pub(super) const OWNER: usize = 0x33;
    pub(super) const CASTER: usize = 0x3C;
    /// Of a token counter: 0 for the other class whose records are as long.
    pub(super) const COUNTER: usize = 0x47;
    pub(super) const COUNT: usize = 0x49;
    /// Of a token counter: 1 at its least, `1 << 16` at its most, else 0.
    pub(super) const LIMIT: usize = 0x51;
    /// Of a token counter: 1.
    pub(super) const LAST: usize = 0x59;
}

/// How far a token counter has come. Some counts are not whole: Chen's Accumulating
/// Flame gains a quarter a hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Count(i32);

impl Count {
    /// The count the save keeps as this 20.12 fixed-point number.
    #[must_use]
    pub fn from_fixed(fixed: i32) -> Self {
        Self(fixed)
    }
}

/// As a number, with two decimals at most.
impl Serialize for Count {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let hundredths = (i64::from(self.0) * 100 + (1 << (FRACTION_BITS - 1))) >> FRACTION_BITS;
        if hundredths % 100 == 0 {
            return serializer.serialize_i64(hundredths / 100);
        }
        // Divided whole: added up from its parts it would not be the nearest to two decimals.
        let hundredths = i32::try_from(hundredths).unwrap_or_default();
        serializer.serialize_f64(f64::from(hundredths) / 100.0)
    }
}

/// A token counter in the pool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Counter {
    owner: PlayerId,
    added: GameLoop,
    /// The index of its type among the behaviors the game loaded.
    kind: u16,
    count: Count,
}

/// The token counters of the players, as a rejoin save has them.
///
/// ```no_run
/// use hots_live::format::mpq::Archive;
/// use hots_live::player::PlayerId;
/// use hots_live::save::Counters;
/// use hots_live::tracker::GameLoop;
///
/// let archive = Archive::open(std::fs::read("0x1A5167E6.StormSave")?)?;
/// let counters = Counters::read(&archive)?;
/// // What the talent that player 1 picked in game loop 10 000 counts.
/// let player = PlayerId::new(1).unwrap();
/// println!("{:?}", counters.added(player, GameLoop::new(10_001)));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Counters(Box<[Counter]>);

/// Why the counters of a save could not be read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CountersError {
    /// The archive, or the pool in it, could not be read.
    #[error(transparent)]
    Archive(#[from] MpqError),
    /// The pool is too short to say how many slots it has.
    #[error("{FILE} has no header")]
    NoHeader,
    /// A slot is not there: the pool is not laid out as expected.
    #[error("{FILE} has no slot {slot} where it should be")]
    NoSlot {
        /// Its number.
        slot: u32,
    },
}

impl Counters {
    /// Reads the counters out of a save's archive.
    ///
    /// # Errors
    ///
    /// When the pool is missing or cannot be read, or as [`Counters::parse`].
    pub fn read(archive: &Archive) -> Result<Self, CountersError> {
        Self::parse(&archive.read_file(FILE)?)
    }

    /// Reads the counters out of `save.ioSync34`.
    ///
    /// # Errors
    ///
    /// When it is not laid out as the game writes it.
    pub fn parse(pool: &[u8]) -> Result<Self, CountersError> {
        let (Some(used), Some(capacity)) = (u32_at(pool, 0), u32_at(pool, 4)) else {
            return Err(CountersError::NoHeader);
        };
        let pool = Pool {
            bytes: pool,
            capacity,
        };
        let mut counters = Vec::new();
        let mut at = HEADER_LEN;
        for slot in 0..used {
            match pool.slot(slot, at) {
                None => return Err(CountersError::NoSlot { slot }),
                Some(Slot::Free) => at += FREE_LEN,
                Some(Slot::Used) => {
                    let end = pool.end(slot, at, slot + 1 == used)?;
                    if end == at + COUNTER_LEN {
                        counters.extend(pool.counter(at));
                    }
                    at = end;
                }
            }
        }
        Ok(Self(counters.into()))
    }

    /// The counters `player` got at `at`, by type: how far the type is past the first of
    /// them in the game's list of behaviors, and the count. Of several of a type (each of
    /// the Lost Vikings has one) the highest.
    #[must_use]
    pub fn added(&self, player: PlayerId, at: GameLoop) -> Box<[(u16, Count)]> {
        let mut kinds: BTreeMap<u16, Count> = BTreeMap::new();
        for counter in &self.0 {
            if (counter.owner, counter.added) == (player, at) {
                let count = kinds.entry(counter.kind).or_insert(counter.count);
                *count = counter.count.max(*count);
            }
        }
        let first = kinds.keys().next().copied().unwrap_or_default();
        kinds
            .into_iter()
            .map(|(kind, count)| (kind.saturating_sub(first), count))
            .collect()
    }
}

/// What a slot holds.
enum Slot {
    Free,
    Used,
}

struct Pool<'a> {
    bytes: &'a [u8],
    capacity: u32,
}

impl Pool<'_> {
    /// Slot number `slot`, if it is at `at`.
    fn slot(&self, slot: u32, at: usize) -> Option<Slot> {
        let bytes = self.bytes.get(at..)?;
        // The slot's number four times over (the two bits below it belong to the
        // generation), or, once it was given back, the next one's, negated.
        let tag = u16_at(bytes, at::TAG)?;
        let number = truncated(slot) << 2;
        let given_back = truncated(slot).wrapping_add(1).wrapping_mul(4);
        if tag != number && tag != given_back.wrapping_neg() {
            return None;
        }
        if u16_at(bytes, 0)? == 0 {
            return None;
        }
        if tag == number && is_behavior(bytes) {
            return Some(Slot::Used);
        }
        let link = |at| u16_at(bytes, at).is_some_and(|link| self.is_link(link));
        (tag != number && link(4) && link(6)).then_some(Slot::Free)
    }

    fn is_slot(&self, slot: u32, at: usize) -> bool {
        self.slot(slot, at).is_some()
    }

    /// Where slot number `slot`, a behavior at `at`, ends: where the next one starts.
    fn end(&self, slot: u32, at: usize, last: bool) -> Result<usize, CountersError> {
        // A counter's length is known, and a search might take its count for the next
        // slot's number. What follows the last slot is not the pool's, so that one is
        // taken for a counter if it looks like one.
        let counter = at + COUNTER_LEN;
        let next = slot + 1;
        if last || (self.is_counter(at) && self.is_slot(next, counter)) {
            return Ok(counter);
        }
        (at + COMMON_LEN..self.bytes.len())
            .find(|&at| self.is_slot(next, at))
            .ok_or(CountersError::NoSlot { slot: next })
    }

    fn is_link(&self, link: u16) -> bool {
        link == NOWHERE || u32::from(link) <= self.capacity
    }

    /// Whether the behavior at `at` looks like a token counter.
    fn is_counter(&self, at: usize) -> bool {
        self.bytes.get(at..).is_some_and(|bytes| {
            u16_at(bytes, at::COUNTER).is_some_and(|field| field != 0)
                && matches!(u32_at(bytes, at::LIMIT), Some(0 | 1 | 0x1_0000))
                && bytes.get(at::LAST) == Some(&1)
        })
    }

    /// The token counter at `at`, a behavior, if it is one and a player's.
    fn counter(&self, at: usize) -> Option<Counter> {
        if !self.is_counter(at) {
            return None;
        }
        let bytes = self.bytes.get(at..)?;
        Some(Counter {
            owner: PlayerId::new(*bytes.get(at::OWNER)?)?,
            added: GameLoop::new(u32_at(bytes, at::ADDED)?),
            kind: u16_at(bytes, at::KIND)?,
            count: Count::from_fixed(u32_at(bytes, at::COUNT)?.cast_signed()),
        })
    }
}

/// Whether `bytes` begin with the fields every behavior has.
fn is_behavior(bytes: &[u8]) -> bool {
    let player = |at| bytes.get(at).is_some_and(|&id| id <= 16);
    bytes.len() >= COMMON_LEN
        && u16_at(bytes, at::KIND) == u16_at(bytes, at::KIND_AGAIN)
        && player(at::OWNER)
        && player(at::CASTER)
}

/// The slot's number as far as its tag holds it.
fn truncated(slot: u32) -> u16 {
    u16::try_from(slot & 0xFFFF).unwrap_or_default()
}

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    let bytes = bytes.get(at..)?.first_chunk()?;
    Some(u16::from_le_bytes(*bytes))
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    let bytes = bytes.get(at..)?.first_chunk()?;
    Some(u32::from_le_bytes(*bytes))
}
