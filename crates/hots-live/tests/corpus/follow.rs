use std::fs;
use std::path::PathBuf;

use hots_live::follow::Follower;
use hots_live::format::mpq::Archive;
use hots_live::save::RejoinSave;
use hots_live::snapshot::{Phase, Snapshot};

use crate::corpus;
use crate::folders_support::Folders;
use crate::scoreboard_support::scoreboard;

/// What the game wrote during the captured match.
enum Write {
    /// The tracker stream as it stood.
    Stream(PathBuf),
    /// A rejoin save.
    Save(PathBuf),
}

/// The capture's writes in the order the game made them: the live snapshots were
/// taken every 10 seconds, the saves copied as they appeared; both are named by time.
fn timeline() -> Vec<(String, Write)> {
    let capture = corpus::capture();
    let mut writes: Vec<(String, Write)> = fs::read_dir(capture.join("live"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .map(|dir| {
            let time = dir.file_name().unwrap().to_string_lossy().into_owned();
            (
                time,
                Write::Stream(dir.join("TempWriteReplayP1/replay.tracker.events")),
            )
        })
        .collect();
    writes.extend(
        corpus::files("dragon-shire/files", "StormSave")
            .into_iter()
            .map(|path| {
                let name = path.file_name().unwrap().to_string_lossy().into_owned();
                (name[..8].to_owned(), Write::Save(path))
            }),
    );
    writes.sort_by(|a, b| a.0.cmp(&b.0));
    writes
}

#[test]
#[ignore = "needs ./corpus (see CLAUDE.md)"]
fn following_the_capture_live_ends_with_the_replays_scoreboard() {
    let capture = corpus::capture();
    let folders = Folders::new();
    folders
        .write_lobby(&fs::read(capture.join("files/13-44-00_replay.server.battlelobby")).unwrap());
    let mut follower = Follower::new(folders.game());

    let mut published: Vec<Snapshot> = Vec::new();
    let mut written = 0;
    for (_, write) in timeline() {
        match write {
            // The game only ever appends to the stream.
            Write::Stream(path) => {
                let stream = fs::read(path).unwrap();
                folders.append_stream(&stream[written..]);
                written = stream.len();
            }
            Write::Save(path) => {
                folders.write_save(
                    "1/2-Hero-1-1",
                    "0x1A5167E6.StormSave",
                    &fs::read(path).unwrap(),
                );
            }
        }
        published.extend(follower.poll().cloned());
    }

    // Playing from the first poll (the stream already seats everyone), then over once.
    let phases: Vec<Phase> = published.iter().map(|s| s.phase).collect();
    let ended = phases.iter().position(|p| *p == Phase::Ended).unwrap();
    assert!(
        phases[..ended].iter().all(|p| *p == Phase::Playing),
        "{phases:?}"
    );
    assert!(
        phases[ended..].iter().all(|p| *p == Phase::Ended),
        "{phases:?}"
    );

    let last = published.last().unwrap();
    let replay = Archive::open(
        fs::read(capture.join("2026-12-01 14.04.37 Dragon Shire.StormReplay")).unwrap(),
    )
    .unwrap();
    let board = scoreboard(&replay.read_file("replay.tracker.events").unwrap());
    let save =
        Archive::open(fs::read(capture.join("files/14-04-39_0x1A5167E6.StormSave")).unwrap())
            .unwrap();
    let save = RejoinSave::read(&save).unwrap();
    assert_eq!(last.players.len(), 10);
    for (slot, (player, saved)) in last.players.iter().zip(save.players()).enumerate() {
        let stat = |name: &str| board[name][slot];
        assert_eq!(
            i64::from(player.takedowns),
            stat("Takedowns"),
            "slot {slot}"
        );
        assert_eq!(i64::from(player.deaths), stat("Deaths"), "slot {slot}");
        assert_eq!(i64::from(player.level), stat("Level"), "slot {slot}");
        let tiers = (1..=7)
            .filter(|tier| stat(&format!("Tier{tier}Talent")) > 0)
            .count();
        assert_eq!(player.talents.len(), tiers, "slot {slot}");
        assert_eq!(player.stats, Some(saved.stats), "slot {slot}");
        assert!(
            player.name.is_some() && player.hero.is_some(),
            "slot {slot}"
        );
    }
}
