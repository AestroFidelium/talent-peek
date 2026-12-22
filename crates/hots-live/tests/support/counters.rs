//! Pools of behaviors, `save.ioSync34`, in the layout the game writes, with the token
//! counters in them.

use std::collections::BTreeMap;

use bolero::TypeGenerator;
use hots_live::player::PlayerId;
use hots_live::save::{Count, Counters};
use hots_live::tracker::GameLoop;

/// Where a record's own class begins, past the fields every behavior has: also how long
/// the shortest record is.
const COMMON: usize = 0x47;

/// A token counter.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) struct CounterScenario {
    /// Whose: slot 0 is the map's.
    #[generator(0u8..=15)]
    pub(crate) owner: u8,
    /// The game loop it was added at: one of a few, so counters come in groups.
    #[generator(0u32..=3)]
    pub(crate) added: u32,
    /// The index of its type: one of a few, so a player may have two of a type.
    #[generator(1u16..=9)]
    pub(crate) kind: u16,
    pub(crate) count: AnyCount,
    pub(crate) limit: Limit,
}

/// How far a counter has come.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum AnyCount {
    /// As nearly every quest counts.
    Whole(#[generator(0u16..=1000)] u16),
    /// In 20.12 fixed point.
    Fixed(i32),
}

impl AnyCount {
    fn fixed(self) -> i32 {
        match self {
            Self::Whole(count) => i32::from(count) * 4096,
            Self::Fixed(fixed) => fixed,
        }
    }
}

/// Where a count stands, as the record tells it.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum Limit {
    Between,
    AtLeast,
    AtMost,
}

/// A slot of the pool.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum Slot {
    /// Given back.
    Free,
    Counter(CounterScenario),
    /// A behavior of another class, with this many bytes after the common fields.
    Other(#[generator(0usize..=170)] usize),
    /// One of a class whose records are as long as a counter's.
    Lookalike(#[generator(0u16..=300)] u16),
}

/// A pool: its slots, and what follows them.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct PoolScenario {
    #[generator(bolero::produce::<Vec<Slot>>().with().len(0usize..=12))]
    pub(crate) slots: Vec<Slot>,
    /// Slots the pool has room for and never used.
    #[generator(0u8..=20)]
    pub(crate) spare: u8,
    /// How much of the file follows the last slot.
    #[generator(0usize..=64)]
    pub(crate) trailer: usize,
}

/// `len` bytes that no slot starts at: a slot's number would have to be in the thousands.
fn filler(len: usize) -> impl Iterator<Item = u8> {
    (0x80..=0xEF).cycle().take(len)
}

/// The fields every behavior has.
fn common(slot: u16, kind: u16, added: u32, owner: u8) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend(1u16.to_le_bytes());
    out.extend((slot << 2).to_le_bytes());
    // Its neighbours in its unit's list: none.
    out.extend([0xFF; 4]);
    out.extend(kind.to_le_bytes());
    out.extend(added.to_le_bytes());
    out.resize(0x31, 0);
    out.extend(kind.to_le_bytes());
    out.push(owner);
    out.resize(0x3C, 0);
    out.push(owner);
    out.resize(COMMON, 0);
    out
}

impl CounterScenario {
    fn encode(&self, slot: u16) -> Vec<u8> {
        let limit: u32 = match self.limit {
            Limit::Between => 0,
            Limit::AtLeast => 1,
            Limit::AtMost => 1 << 16,
        };
        let mut out = common(slot, self.kind, self.added, self.owner);
        out.extend(0x0101u16.to_le_bytes());
        // The count, twice.
        out.extend(self.count.fixed().to_le_bytes());
        out.extend(self.count.fixed().to_le_bytes());
        out.extend(limit.to_le_bytes());
        out.extend(0u32.to_le_bytes());
        out.push(1);
        out
    }
}

/// `save.ioSync34` with these slots.
pub(crate) fn pool(slots: &[Slot], spare: u8, trailer: usize) -> Vec<u8> {
    let used = u32::try_from(slots.len()).unwrap();
    let mut out = Vec::new();
    out.extend(used.to_le_bytes());
    out.extend((used + u32::from(spare)).to_le_bytes());
    for (n, slot) in (0u16..).zip(slots) {
        match slot {
            Slot::Free => {
                out.extend(3u16.to_le_bytes());
                out.extend(((n + 1) * 4).wrapping_neg().to_le_bytes());
                out.extend(0u16.to_le_bytes());
                out.extend(0xFFFFu16.to_le_bytes());
            }
            Slot::Counter(counter) => out.extend(counter.encode(n)),
            Slot::Other(len) => {
                out.extend(common(n, 700, 5, 1));
                out.extend(filler(*len));
            }
            Slot::Lookalike(number) => {
                out.extend(common(n, 701, 5, 1));
                out.extend([0; 10]);
                out.extend(u32::from(*number).to_le_bytes());
                out.extend([0; 5]);
            }
        }
    }
    out.extend(filler(trailer));
    out
}

/// The counters of a save that has just these.
pub(crate) fn counters(all: &[CounterScenario]) -> Counters {
    let slots: Vec<Slot> = all.iter().copied().map(Slot::Counter).collect();
    Counters::parse(&pool(&slots, 0, 0)).unwrap()
}

/// What `all` says `player` got at `at`, the plainest way: a type once, with its highest
/// count, and the types by how far they are past the first.
pub(crate) fn added(all: &[CounterScenario], player: PlayerId, at: GameLoop) -> Vec<(u16, Count)> {
    let mut kinds: BTreeMap<u16, i32> = BTreeMap::new();
    for counter in all {
        if counter.owner == player.get() && counter.added == at.get() {
            let count = counter.count.fixed();
            let highest = kinds.entry(counter.kind).or_insert(count);
            *highest = count.max(*highest);
        }
    }
    let first = kinds.keys().next().copied().unwrap_or(0);
    kinds
        .into_iter()
        .map(|(kind, count)| (kind - first, Count::from_fixed(count)))
        .collect()
}

impl PoolScenario {
    pub(crate) fn encode(&self) -> Vec<u8> {
        pool(&self.slots, self.spare, self.trailer)
    }

    pub(crate) fn counters(&self) -> Vec<CounterScenario> {
        self.slots
            .iter()
            .filter_map(|slot| match slot {
                Slot::Counter(counter) => Some(*counter),
                _ => None,
            })
            .collect()
    }
}
