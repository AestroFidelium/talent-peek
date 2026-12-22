//! The pool of behaviors of a rejoin save, which the shell reads once in 90 seconds.
//!
//! The pool is synthetic, in the proportions of a recorded one: about 1 000 slots in
//! 190 KB, a fifth of them given back and as many counters, then 420 KB of other state.
#![expect(
    clippy::unwrap_used,
    reason = "bench setup: a pool that fails to read is a broken bench"
)]

#[path = "../tests/support/counters.rs"]
#[expect(dead_code, reason = "the bench only writes pools")]
mod counters_support;

use counters_support::{AnyCount, CounterScenario, Limit, Slot, pool};
use divan::counter::BytesCount;
use divan::{Bencher, black_box};
use hots_live::save::Counters;

fn main() {
    divan::main();
}

fn recorded(slots: u16) -> Vec<u8> {
    let slots: Vec<Slot> = (0..slots)
        .map(|n| match n % 5 {
            0 => Slot::Free,
            1 => Slot::Counter(CounterScenario {
                owner: 1 + u8::try_from(n % 10).unwrap(),
                added: u32::from(n) * 16,
                kind: n,
                count: AnyCount::Whole(n % 100),
                limit: Limit::Between,
            }),
            _ => Slot::Other(usize::from(n % 7) * 57),
        })
        .collect();
    pool(&slots, 50, 420_000)
}

/// `slots`: a pool early in a match, and a long match's.
#[divan::bench(args = [400, 1000])]
fn counters(bencher: Bencher, slots: u16) {
    let pool = recorded(slots);
    bencher
        .counter(BytesCount::of_slice(&pool))
        .bench(|| Counters::parse(black_box(&pool)).unwrap());
}
