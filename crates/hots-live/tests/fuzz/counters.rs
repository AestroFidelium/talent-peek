use bolero::{TypeGenerator, check};
use hots_live::save::{Counters, CountersError};

use crate::counters_support::{PoolScenario, Slot, pool};

#[test]
fn a_pool_never_panics_on_arbitrary_bytes() {
    check!().for_each(|bytes| {
        let _ = Counters::parse(bytes);
    });
}

/// A valid pool with one byte changed.
#[derive(Debug, TypeGenerator)]
struct Damaged {
    pool: PoolScenario,
    at: usize,
    byte: u8,
}

#[test]
fn a_pool_never_panics_on_a_damaged_file() {
    check!().with_type::<Damaged>().for_each(|damaged| {
        let mut bytes = damaged.pool.encode();
        let len = bytes.len();
        bytes[damaged.at % len] = damaged.byte;
        let _ = Counters::parse(&bytes);
    });
}

#[test]
fn a_pool_without_its_header_is_refused() {
    check!()
        .with_generator(bolero::produce::<Vec<u8>>().with().len(0usize..=7))
        .for_each(|bytes| {
            assert_eq!(Counters::parse(bytes).err(), Some(CountersError::NoHeader));
        });
}

/// A slot whose bytes hold nothing that could pass for the next one's.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Plain {
    Free,
    Behavior(#[generator(0usize..=170)] usize),
}

impl Plain {
    fn slot(self) -> Slot {
        match self {
            Self::Free => Slot::Free,
            Self::Behavior(len) => Slot::Other(len),
        }
    }
}

/// A pool cut off before one of its slots.
#[derive(Debug, TypeGenerator)]
struct CutShort {
    #[generator(bolero::produce::<Vec<Plain>>().with().len(0usize..=8))]
    before: Vec<Plain>,
    next: Slot,
}

#[test]
fn a_pool_that_ends_before_its_last_slot_is_refused() {
    check!().with_type::<CutShort>().for_each(|cut| {
        let before: Vec<Slot> = cut.before.iter().map(|plain| plain.slot()).collect();
        let whole = [before.as_slice(), &[cut.next]].concat();
        let mut bytes = pool(&whole, 0, 0);
        bytes.truncate(pool(&before, 0, 0).len());
        let slot = u32::try_from(before.len()).unwrap();
        assert_eq!(
            Counters::parse(&bytes).err(),
            Some(CountersError::NoSlot { slot })
        );
    });
}
