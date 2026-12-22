use hots_live::format::mpq::Archive;
use hots_live::game::{Game, Input};
use hots_live::lobby::Lobby;
use hots_live::save::{Count, PlayerStats};
use hots_live::snapshot::{Added, Origin, Phase, Ride};
use hots_live::tracker::{TrackerEvent, TrackerTail, Vehicle};

use crate::corpus;

/// The largest message a Twitch extension may send.
const BUDGET: usize = 5 * 1024;

/// Totals as large as a long match makes them, for the players' `x`.
const LARGE: PlayerStats = PlayerStats {
    hero_damage: 199_999,
    siege_damage: 499_999,
    healing: 199_999,
    damage_taken: 199_999,
    experience: 49_999,
    self_healing: 99_999,
};

/// More quests than a player has in a real match (24 counters for all ten at most), with
/// counts as long as they get.
fn quests() -> Vec<Added> {
    let count = |whole: i32| Count::from_fixed(whole * 4096);
    let origins = [Origin::Hero, Origin::Talent(0), Origin::Talent(3)];
    origins
        .map(|origin| Added {
            origin,
            counts: [(0, count(30_000)), (4731, count(150))].into(),
        })
        .into()
}

#[test]
#[ignore = "needs ./corpus (see CLAUDE.md)"]
fn every_real_match_replays_to_an_end_that_fits_a_message() {
    for path in corpus::files("replays", "StormReplay") {
        let archive = Archive::open(std::fs::read(&path).unwrap()).unwrap();
        let lobby = Lobby::parse(&archive.read_file("replay.server.battlelobby").unwrap()).unwrap();
        let stream = archive.read_file("replay.tracker.events").unwrap();

        let mut game = Game::default();
        game.on(Input::NewMatch(Some(lobby))).unwrap();
        for frame in TrackerTail::default().feed(&stream).unwrap() {
            if let Some(event) = TrackerEvent::decode(&frame).unwrap() {
                let at = frame.game_loop();
                game.on(Input::Tracker { at, event }).unwrap();
            }
        }

        let mut snapshot = game.snapshot();
        assert_eq!(snapshot.phase, Phase::Ended, "{}", path.display());
        assert_eq!(snapshot.players.len(), 10, "{}", path.display());
        assert!(
            snapshot
                .players
                .iter()
                .all(|p| p.name.is_some() && p.hero.is_some())
        );
        // The longest a name and clan can be: 12 letters of two bytes each, 4 letters.
        for player in &mut snapshot.players {
            player.name = Some("Ж".repeat(12).into());
            player.clan = Some("ABCD".into());
            player.stats = Some(LARGE);
            player.solo_kills = player.solo_kills.max(10);
            player.counters = quests();
        }
        // The most players that can sit in vehicles: both seats of both teams'.
        for player in snapshot.players.iter_mut().take(4) {
            player.vehicle = Some(Ride {
                vehicle: Vehicle::TriglavGunner,
                level: 20,
            });
        }
        let json = serde_json::to_string(&snapshot).unwrap();
        assert!(
            json.len() <= BUDGET,
            "{} bytes: {}",
            json.len(),
            path.display()
        );
    }
}
