use bolero::{TypeGenerator, check};
use hots_live::tracker::{EventError, StreamError, TrackerEvent, TrackerTail};

use crate::versioned_support::Node;

/// Arbitrary bytes, fed in arbitrary chunks.
#[derive(Debug, TypeGenerator)]
struct Noise {
    #[generator(bolero::produce::<Vec<Vec<u8>>>().with().len(0usize..=4))]
    chunks: Vec<Vec<u8>>,
}

#[test]
fn tail_and_decoder_never_panic_on_arbitrary_bytes() {
    check!().with_type::<Noise>().for_each(|noise| {
        let mut tail = TrackerTail::default();
        for chunk in &noise.chunks {
            match tail.feed(chunk) {
                Ok(frames) => {
                    for frame in &frames {
                        let _ = TrackerEvent::decode(frame);
                    }
                }
                Err(_) => return,
            }
        }
    });
}

fn frame(delta: &Node, id: &Node, body: &Node) -> Vec<u8> {
    let mut out = Vec::new();
    delta.encode(&mut out);
    id.encode(&mut out);
    body.encode(&mut out);
    out
}

fn delta() -> Node {
    Node::Choice(0, Box::new(Node::Vint(3)))
}

#[test]
fn bytes_that_are_no_stream_are_an_error() {
    let result = TrackerTail::default().feed(&[0x0A, 0x00]);
    assert!(
        matches!(result, Err(StreamError::Malformed(_))),
        "{result:?}"
    );
}

#[test]
fn a_frame_of_the_wrong_shape_is_an_error() {
    let not_a_delta = frame(&Node::Blob(b"x".to_vec()), &Node::Vint(10), &Node::Vint(0));
    assert_eq!(
        TrackerTail::default().feed(&not_a_delta),
        Err(StreamError::BadFrame { at: 0 })
    );
    let not_an_id = frame(&delta(), &Node::Blob(b"x".to_vec()), &Node::Vint(0));
    assert_eq!(
        TrackerTail::default().feed(&not_an_id),
        Err(StreamError::BadFrame { at: 0 })
    );
}

#[test]
fn a_value_that_never_ends_is_an_error_not_a_growing_buffer() {
    // A blob that claims 64 MiB, fed a MiB at a time.
    let mut tail = TrackerTail::default();
    let mut header = Vec::new();
    Node::Choice(0, Box::new(Node::Vint(0))).encode(&mut header);
    header.extend([0x09, 0x14, 0x02, 0x80, 0x80, 0x80, 0x40]);
    let mut result = tail.feed(&header).map(|frames| frames.len());
    for _ in 0..8 {
        if result.is_err() {
            break;
        }
        result = tail.feed(&vec![0; 1 << 20]).map(|frames| frames.len());
    }
    assert_eq!(result, Err(StreamError::Overlong));
}

/// A stat event's bytes, from its name and data entries.
fn stat(name: &str, strings: &[(&str, Node)], ints: &[(&str, Node)]) -> Vec<u8> {
    let entries = |pairs: &[(&str, Node)]| {
        Node::Optional(Some(Box::new(Node::Array(
            pairs
                .iter()
                .map(|(key, value)| {
                    Node::Struct(vec![
                        (
                            0,
                            Node::Struct(vec![(0, Node::Blob(key.as_bytes().to_vec()))]),
                        ),
                        (1, value.clone()),
                    ])
                })
                .collect(),
        ))))
    };
    let body = Node::Struct(vec![
        (0, Node::Blob(name.as_bytes().to_vec())),
        (1, entries(strings)),
        (2, entries(ints)),
    ]);
    frame(&delta(), &Node::Vint(10), &body)
}

fn decode(bytes: &[u8]) -> Result<Option<TrackerEvent>, EventError> {
    let frames = TrackerTail::default().feed(bytes).unwrap();
    TrackerEvent::decode(&frames[0])
}

#[test]
fn a_followed_event_without_its_data_is_an_error() {
    let no_player = stat(
        "TalentChosen",
        &[("PurchaseName", Node::Blob(b"T".to_vec()))],
        &[],
    );
    assert!(matches!(
        decode(&no_player),
        Err(EventError::Missing {
            key: "PlayerID",
            ..
        })
    ));

    let bad_player = stat(
        "LevelUp",
        &[],
        &[("PlayerID", Node::Vint(99)), ("Level", Node::Vint(3))],
    );
    assert!(matches!(
        decode(&bad_player),
        Err(EventError::Invalid {
            key: "PlayerID",
            ..
        })
    ));

    let bad_team = stat(
        "PlayerInit",
        &[("ToonHandle", Node::Blob(b"2-Hero-1-5".to_vec()))],
        &[("PlayerID", Node::Vint(1)), ("Team", Node::Vint(3))],
    );
    assert!(matches!(
        decode(&bad_team),
        Err(EventError::Invalid { key: "Team", .. })
    ));

    let bad_level = stat(
        "LevelUp",
        &[],
        &[("PlayerID", Node::Vint(1)), ("Level", Node::Vint(-1))],
    );
    assert!(matches!(
        decode(&bad_level),
        Err(EventError::Invalid { key: "Level", .. })
    ));

    let bad_killer = stat(
        "PlayerDeath",
        &[],
        &[
            ("PlayerID", Node::Vint(1)),
            ("KillingPlayer", Node::Vint(0)),
        ],
    );
    assert!(matches!(
        decode(&bad_killer),
        Err(EventError::Invalid {
            key: "KillingPlayer",
            ..
        })
    ));

    let text_not_utf8 = stat(
        "PlayerSpawned",
        &[("Hero", Node::Blob(vec![0xFF]))],
        &[("PlayerID", Node::Vint(1))],
    );
    assert!(matches!(
        decode(&text_not_utf8),
        Err(EventError::Missing { key: "Hero", .. })
    ));
}

#[test]
fn a_stat_event_without_a_name_is_skipped() {
    let nameless = frame(&delta(), &Node::Vint(10), &Node::Struct(vec![]));
    assert_eq!(decode(&nameless), Ok(None));
}

#[test]
fn a_scoreboard_without_levels_is_an_error() {
    let columns = Node::Struct(vec![(0, Node::Array(vec![]))]);
    let board = frame(&delta(), &Node::Vint(11), &columns);
    assert!(matches!(
        decode(&board),
        Err(EventError::Missing { key: "Level", .. })
    ));
    let nothing = frame(&delta(), &Node::Vint(11), &Node::Struct(vec![]));
    assert!(matches!(
        decode(&nothing),
        Err(EventError::Missing { key: "Level", .. })
    ));
}

/// A tracker event's bytes, from its id and its fields.
fn event(id: i64, fields: Vec<(i64, Node)>) -> Vec<u8> {
    frame(&delta(), &Node::Vint(id), &Node::Struct(fields))
}

fn name(name: &str) -> Node {
    Node::Blob(name.as_bytes().to_vec())
}

#[test]
fn a_unit_event_without_its_data_is_an_error() {
    let tag = || vec![(0, Node::Vint(7)), (1, Node::Vint(1))];
    let with = |field: (i64, Node)| tag().into_iter().chain([field]).collect::<Vec<_>>();
    for (event, missing) in [
        (event(1, tag()), "type"),
        (event(1, vec![(2, name("HeroMuradin"))]), "index"),
        (event(1, with((2, name("HeroMuradin")))), "owner"),
        (event(1, vec![(2, name("VehicleDragon"))]), "index"),
        (event(2, vec![(0, Node::Vint(7))]), "recycle"),
        (event(3, tag()), "owner"),
        (event(3, vec![(2, Node::Vint(1))]), "index"),
        (event(5, vec![(1, name("VehicleDragonUpgrade"))]), "player"),
        (
            event(
                5,
                vec![(0, Node::Vint(1)), (1, name("VehicleDragonUpgrade"))],
            ),
            "count",
        ),
    ] {
        assert!(
            matches!(decode(&event), Err(EventError::Missing { key, .. }) if key == missing),
            "{missing}: {:?}",
            decode(&event)
        );
    }
}

#[test]
fn unit_data_out_of_range_is_an_error() {
    for (event, invalid) in [
        (
            event(2, vec![(0, Node::Vint(-1)), (1, Node::Vint(1))]),
            "index",
        ),
        (
            event(2, vec![(0, Node::Vint(1)), (1, Node::Vint(1 << 40))]),
            "recycle",
        ),
        (
            event(
                5,
                vec![
                    (0, Node::Vint(16)),
                    (1, name("VehicleDragonUpgrade")),
                    (2, Node::Vint(1)),
                ],
            ),
            "player",
        ),
        (
            event(
                5,
                vec![
                    (0, Node::Vint(1)),
                    (1, name("VehicleDragonUpgrade")),
                    (2, Node::Vint(-1)),
                ],
            ),
            "count",
        ),
    ] {
        assert!(
            matches!(decode(&event), Err(EventError::Invalid { key, .. }) if key == invalid),
            "{invalid}: {:?}",
            decode(&event)
        );
    }
}
