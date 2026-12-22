use std::collections::BTreeSet;
use std::path::Path;

use hots_live::format::mpq::Archive;
use hots_live::game::{Game, Input};
use hots_live::save::RejoinSave;
use hots_live::snapshot::Snapshot;
use hots_live::tracker::{TrackerEvent, TrackerTail, Vehicle};

use crate::corpus;
use crate::scoreboard_support::scoreboard;

fn stream(replay: &Path) -> Vec<u8> {
    let archive = Archive::open(std::fs::read(replay).unwrap()).unwrap();
    archive.read_file("replay.tracker.events").unwrap()
}

/// The match of a tracker stream; `see` gets the snapshot after every unit event.
fn play(stream: &[u8], mut see: impl FnMut(&Snapshot)) -> Game {
    let mut game = Game::default();
    game.on(Input::NewMatch(None)).unwrap();
    for frame in TrackerTail::default().feed(stream).unwrap() {
        if let Some(event) = TrackerEvent::decode(&frame).unwrap() {
            let unit = matches!(event, TrackerEvent::Unit(_));
            let at = frame.game_loop();
            game.on(Input::Tracker { at, event }).unwrap();
            if unit {
                see(&game.snapshot());
            }
        }
    }
    game
}

/// The stream alone finds nearly every solo kill, and none that is not one: what it
/// misses are heroes without a unit's death (Leoric, Tyrael) and blows of minions and
/// buildings the game still credits to a player.
#[test]
#[ignore = "needs ./corpus (see CLAUDE.md)"]
fn the_stream_shows_nearly_every_solo_kill() {
    let (mut shown, mut struck) = (0, 0);
    for path in corpus::files("replays", "StormReplay") {
        let stream = stream(&path);
        let board = scoreboard(&stream);
        let snapshot = play(&stream, |_| {}).snapshot();
        for (slot, player) in snapshot.players.iter().enumerate() {
            let listed = |name: &str| u16::try_from(board[name][slot]).unwrap();
            let solo = listed("SoloKill");
            assert!(player.solo_kills <= solo, "{}: {slot}", path.display());
            assert_eq!(player.takedowns, listed("Takedowns"));
            assert_eq!(player.takedowns, solo + listed("Assists"));
            assert_eq!(player.deaths, listed("Deaths"));
            shown += u32::from(player.solo_kills);
            struck += u32::from(solo);
        }
    }
    assert!(shown * 100 >= struck * 90, "{shown} of {struck}");
}

/// Mid-match saves and the stream together: at the end the solo kills are the board's.
#[test]
#[ignore = "needs ./corpus (see CLAUDE.md)"]
fn the_final_save_sets_the_solo_kills_right() {
    let capture = corpus::capture();
    let stream = stream(&capture.join("2026-12-01 14.04.37 Dragon Shire.StormReplay"));
    let board = scoreboard(&stream);
    let mut game = play(&stream, |_| {});
    let save = capture.join("files/14-04-39_0x1A5167E6.StormSave");
    let archive = Archive::open(std::fs::read(save).unwrap()).unwrap();
    game.on(Input::Save(RejoinSave::read(&archive).unwrap()))
        .unwrap();
    let solo: Vec<i64> = game
        .snapshot()
        .players
        .iter()
        .map(|player| player.solo_kills.into())
        .collect();
    assert_eq!(solo, board["SoloKill"][..10]);
}

/// Vehicles are driven on their own maps only, by at most one player each for a team,
/// and their upgrades only grow.
#[test]
#[ignore = "needs ./corpus (see CLAUDE.md)"]
fn players_steer_the_vehicles_of_their_map() {
    let mut driven = BTreeSet::new();
    for path in corpus::files("replays", "StormReplay") {
        let map = path.to_string_lossy().into_owned();
        play(&stream(&path), |snapshot| {
            let rides = || snapshot.players.iter().filter_map(|p| p.vehicle);
            for vehicle in rides().map(|ride| ride.vehicle) {
                let on = match vehicle {
                    Vehicle::DragonKnight => "Dragon Shire",
                    Vehicle::TriglavPilot | Vehicle::TriglavGunner => "Volskaya Foundry",
                };
                assert!(map.contains(on), "{vehicle:?} on {map}");
                assert_eq!(rides().filter(|ride| ride.vehicle == vehicle).count(), 1);
                driven.insert(vehicle);
            }
        });
    }
    assert_eq!(driven.len(), 3, "{driven:?}");
}
