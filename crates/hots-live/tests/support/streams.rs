//! Small streams the shell tests write, with the inputs they make.

use hots_live::game::Input;
use hots_live::player::PlayerId;
use hots_live::tracker::{GameLoop, TrackerEvent};

use crate::ids_support::{AnyPlayer, ToonParts};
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

/// The input the `nth` event (from 1) of [`level_ups`] makes.
pub(crate) fn level_up(nth: u32) -> Input {
    Input::Tracker {
        at: GameLoop::new(nth),
        event: TrackerEvent::LevelUp {
            player: PlayerId::new(1).unwrap(),
            level: 2,
        },
    }
}

/// A stream that seats players 1 and 2 on team 1 with the accounts `2-Hero-1-<id>`.
pub(crate) fn seated(ids: [u32; 2]) -> Vec<u8> {
    let seat = |player: u8, id: u32| Timed {
        delta: 1,
        event: StreamEvent::PlayerInit {
            player: AnyPlayer(PlayerId::new(player).unwrap()),
            team: 1,
            toon: Some(ToonParts {
                region: 2,
                realm: 1,
                id,
            }),
        },
    };
    TrackerScenario {
        events: vec![seat(1, ids[0]), seat(2, ids[1])],
    }
    .encode()
}
