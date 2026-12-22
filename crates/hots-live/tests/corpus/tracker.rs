use std::collections::BTreeMap;

use hots_live::tracker::{Frame, TrackerEvent, TrackerTail};

use crate::corpus;

fn tally(frames: &[Frame]) -> BTreeMap<&'static str, usize> {
    let mut tally = BTreeMap::new();
    for frame in frames {
        let kind = match TrackerEvent::decode(frame).unwrap() {
            Some(TrackerEvent::PlayerInit { .. }) => "PlayerInit",
            Some(TrackerEvent::PlayerSpawned { .. }) => "PlayerSpawned",
            Some(TrackerEvent::TalentChosen { .. }) => "TalentChosen",
            Some(TrackerEvent::LevelUp { .. }) => "LevelUp",
            Some(TrackerEvent::PlayerDeath { .. }) => "PlayerDeath",
            Some(TrackerEvent::MatchEnded) => "MatchEnded",
            Some(TrackerEvent::Unit(_)) | None => continue,
        };
        *tally.entry(kind).or_default() += 1;
    }
    tally
}

#[test]
#[ignore = "needs ./corpus (see CLAUDE.md)"]
fn the_growing_live_file_decodes_like_the_final_one() {
    let capture = corpus::capture();
    let mut snapshots: Vec<_> = std::fs::read_dir(capture.join("live"))
        .unwrap()
        .map(|entry| {
            entry
                .unwrap()
                .path()
                .join("TempWriteReplayP1/replay.tracker.events")
        })
        .filter(|path| path.exists())
        .collect();
    snapshots.sort();
    assert!(snapshots.len() > 100);

    let mut tail = TrackerTail::default();
    let mut live = Vec::new();
    for snapshot in &snapshots {
        let bytes = std::fs::read(snapshot).unwrap();
        let new = &bytes[usize::try_from(tail.fed()).unwrap()..];
        live.extend(tail.feed(new).unwrap());
    }

    let whole = std::fs::read(capture.join("files/14-04-38_replay.tracker.events")).unwrap();
    let all = TrackerTail::default().feed(&whole).unwrap();
    assert_eq!(live, all);

    let expected = BTreeMap::from([
        ("LevelUp", 220),
        ("MatchEnded", 1),
        ("PlayerDeath", 42),
        ("PlayerInit", 10),
        ("PlayerSpawned", 10),
        ("TalentChosen", 70),
    ]);
    assert_eq!(tally(&all), expected);
}

/// The game writes the scoreboard at the end, and at times also mid-match (one corpus
/// match has one a minute in); only the end counts. Units still die after it.
#[test]
#[ignore = "needs ./corpus (see CLAUDE.md)"]
fn every_match_ends_once_with_its_last_event() {
    for path in corpus::files("replays", "StormReplay") {
        let archive = hots_live::format::mpq::Archive::open(std::fs::read(&path).unwrap()).unwrap();
        let stream = archive.read_file("replay.tracker.events").unwrap();
        let followed: Vec<_> = TrackerTail::default()
            .feed(&stream)
            .unwrap()
            .iter()
            .filter_map(|frame| TrackerEvent::decode(frame).unwrap())
            .filter(|event| !matches!(event, TrackerEvent::Unit(_)))
            .collect();
        let ends = followed
            .iter()
            .filter(|e| **e == TrackerEvent::MatchEnded)
            .count();
        assert_eq!(ends, 1, "{}", path.display());
        assert_eq!(
            followed.last(),
            Some(&TrackerEvent::MatchEnded),
            "{}",
            path.display()
        );
    }
}
