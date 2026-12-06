//! Small streams the shell tests write, with the inputs they make.

use hots_live::game::Input;
use hots_live::player::PlayerId;
use hots_live::tracker::TrackerEvent;

use crate::ids_support::AnyPlayer;
use crate::tracker_support::{StreamEvent, Timed, TrackerScenario};

/// A stream in which player 1 reaches level 2, `times` times over.
pub(crate) fn level_ups(times: usize) -> Vec<u8> {
    let level_up = Timed {
        delta: 1,
        event: StreamEvent::LevelUp {
            player: AnyPlayer(PlayerId::new(1).unwrap()),
            level: 2,
        },
    };
    TrackerScenario {
        events: vec![level_up; times],
    }
    .encode()
}

/// The input each event of [`level_ups`] makes.
pub(crate) fn level_up() -> Input {
    Input::Tracker(TrackerEvent::LevelUp {
        player: PlayerId::new(1).unwrap(),
        level: 2,
    })
}
