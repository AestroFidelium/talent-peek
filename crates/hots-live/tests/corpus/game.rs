use hots_live::format::mpq::Archive;
use hots_live::game::{Game, Input};
use hots_live::lobby::Lobby;
use hots_live::save::PlayerStats;
use hots_live::snapshot::Phase;
use hots_live::tracker::{TrackerEvent, TrackerTail};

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
};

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
                game.on(Input::Tracker(event)).unwrap();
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
