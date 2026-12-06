//! The tracker stream decoder on a whole match: what the shell does when it starts
//! mid-match (the whole file at once) and while the match runs (a 4 KiB page at a time).
//!
//! The stream is synthetic, in the proportions of a recorded 20-minute match: about
//! 9 000 events and 440 KB, mostly units born and dying, a few hundred stat events.
#![expect(
    clippy::unwrap_used,
    reason = "bench setup: a stream that fails to decode is a broken bench"
)]

#[path = "../tests/support/versioned.rs"]
#[expect(dead_code, reason = "the bench only encodes values")]
mod versioned_support;

use divan::counter::BytesCount;
use divan::{Bencher, black_box};
use hots_live::tracker::{TrackerEvent, TrackerTail};
use versioned_support::Node;

fn main() {
    divan::main();
}

fn text(text: &str) -> Node {
    Node::Blob(text.as_bytes().to_vec())
}

/// A stat event with one string and two integers, as most of them are.
fn stat(name: &str, string: (&str, &str), ints: [(&str, i64); 2]) -> Node {
    let entry = |key: &str, value: Node| {
        Node::Struct(vec![(0, Node::Struct(vec![(0, text(key))])), (1, value)])
    };
    Node::Struct(vec![
        (0, text(name)),
        (
            1,
            Node::Optional(Some(Box::new(Node::Array(vec![entry(
                string.0,
                text(string.1),
            )])))),
        ),
        (
            2,
            Node::Optional(Some(Box::new(Node::Array(
                ints.iter()
                    .map(|(key, value)| entry(key, Node::Vint(*value)))
                    .collect(),
            )))),
        ),
        (3, Node::Optional(None)),
    ])
}

/// Unit born (id 1): index, recycle, type, owner, position.
fn unit_born(n: i64) -> Node {
    Node::Struct(vec![
        (0, Node::Vint(n)),
        (1, Node::Vint(1)),
        (
            2,
            text(if n % 3 == 0 {
                "FootmanMinion"
            } else {
                "WizardMinion"
            }),
        ),
        (3, Node::Vint(11 + n % 2)),
        (4, Node::Vint(11 + n % 2)),
        (5, Node::Vint(40 + n % 200)),
        (6, Node::Vint(60 + n % 150)),
    ])
}

/// Unit died (id 2): index, recycle, killer, position.
fn unit_died(n: i64) -> Node {
    Node::Struct(vec![
        (0, Node::Vint(n)),
        (1, Node::Vint(1)),
        (2, Node::Optional(Some(Box::new(Node::Vint(1 + n % 10))))),
        (3, Node::Vint(40 + n % 200)),
        (4, Node::Vint(60 + n % 150)),
    ])
}

fn match_stream() -> Vec<u8> {
    let mut out = Vec::new();
    for n in 0..9_000_i64 {
        let (id, event) = match n % 25 {
            0 => (
                10,
                stat(
                    "TalentChosen",
                    ("PurchaseName", "MuradinMasteryThunderburn"),
                    [("PlayerID", 1 + n % 10), ("Level", 0)],
                ),
            ),
            1 => (
                10,
                stat(
                    "LevelUp",
                    ("Hero", "HeroMuradin"),
                    [("PlayerID", 1 + n % 10), ("Level", n % 30)],
                ),
            ),
            2 => (
                10,
                stat(
                    "RegenGlobePickedUp",
                    ("Hero", "HeroMuradin"),
                    [("PlayerID", 1 + n % 10), ("Level", 0)],
                ),
            ),
            3 => (
                3,
                Node::Struct(vec![
                    (0, Node::Vint(n)),
                    (1, Node::Vint(1)),
                    (2, Node::Vint(5)),
                ]),
            ),
            k if k % 2 == 0 => (1, unit_born(n)),
            _ => (2, unit_died(n)),
        };
        Node::Choice(1, Box::new(Node::Vint(n % 7))).encode(&mut out);
        Node::Vint(id).encode(&mut out);
        event.encode(&mut out);
    }
    out
}

fn decode(frames: &[hots_live::tracker::Frame]) -> usize {
    frames
        .iter()
        .filter(|frame| TrackerEvent::decode(frame).unwrap().is_some())
        .count()
}

/// `piece`: 4 KiB as the game writes the file, 1 MiB for the whole stream at once.
#[divan::bench(args = [4096, 1 << 20])]
fn tail_and_decode(bencher: Bencher, piece: usize) {
    let stream = match_stream();
    bencher.counter(BytesCount::of_slice(&stream)).bench(|| {
        let mut tail = TrackerTail::default();
        let mut followed = 0;
        for chunk in black_box(&stream).chunks(piece.min(stream.len())) {
            followed += decode(&tail.feed(chunk).unwrap());
        }
        black_box(followed)
    });
}
