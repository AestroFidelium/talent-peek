//! The match as it unfolds: a state machine over what the game's files report.
//!
//! The shell reads the files and turns them into [`Input`]s; [`Game::on`] takes each
//! in turn and [`Game::snapshot`] tells what is known so far. Nothing here reads a file
//! or a clock, so a whole match can be replayed from its inputs.

mod roster;
mod units;

use std::collections::BTreeSet;
use std::mem;

use crate::lobby::Lobby;
use crate::player::PlayerId;
use crate::save::RejoinSave;
use crate::snapshot::{Phase, PlayerView, Snapshot};
use crate::toon::ToonHandle;
use crate::tracker::{GameLoop, TrackerEvent};

use roster::Roster;
use units::Units;

/// What the shell reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Input {
    /// A new match is loading: the game wrote its lobby file. `None` when the file
    /// could not be read, so the players go without names.
    NewMatch(Option<Lobby>),
    /// An event of the match's tracker stream.
    Tracker {
        /// When it happened.
        at: GameLoop,
        /// What happened.
        event: TrackerEvent,
    },
    /// The game wrote a rejoin save.
    Save(RejoinSave),
    /// The accounts that have a folder on the streamer's machine, as they are now: the
    /// streamer is the player who plays on one of them.
    Accounts(BTreeSet<ToonHandle>),
}

/// An input that does not fit the match as it stands. The game is left as it was.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TransitionError {
    /// No match is loading: the shell started after the lobby was written, or the
    /// event belongs to a match that is long gone.
    #[error("no match is loading")]
    NoMatch,
    /// The match is loading and no player is seated yet, so there is no one the event
    /// can be about.
    #[error("no player is seated yet")]
    NotStarted,
    /// An event names a player the tracker stream never seated.
    #[error("player {} is not seated", .0.get())]
    UnknownPlayer(PlayerId),
    /// The tracker stream seats a player twice.
    #[error("player {} is seated twice", .0.get())]
    SeatedTwice(PlayerId),
    /// A tracker event after the end of the match.
    #[error("the match is over")]
    Over,
    /// A rejoin save that does not seat the match's players: one left over from
    /// another match.
    #[error("the save is of another match")]
    ForeignSave,
}

/// The match as far as the inputs so far tell.
///
/// ```
/// use hots_live::game::{Game, Input, TransitionError};
/// use hots_live::player::{PlayerId, Team};
/// use hots_live::snapshot::Phase;
/// use hots_live::tracker::{GameLoop, TrackerEvent};
///
/// let mut game = Game::default();
/// let player = PlayerId::new(1).unwrap();
/// let tracker = |at, event| Input::Tracker { at: GameLoop::new(at), event };
/// let seat = tracker(0, TrackerEvent::PlayerInit { player, team: Team::Order, toon: None });
/// assert_eq!(game.on(seat.clone()), Err(TransitionError::NoMatch));
///
/// game.on(Input::NewMatch(None))?;
/// game.on(seat)?;
/// game.on(tracker(1600, TrackerEvent::LevelUp { player, level: 2 }))?;
/// let snapshot = game.snapshot();
/// assert_eq!(snapshot.phase, Phase::Playing);
/// assert_eq!(snapshot.players[0].level, 2);
/// # Ok::<(), TransitionError>(())
/// ```
#[derive(Debug, Clone, Default)]
pub struct Game {
    state: State,
    /// The accounts on the streamer's machine; they outlive a match.
    accounts: BTreeSet<ToonHandle>,
}

#[derive(Debug, Clone, Default)]
enum State {
    /// No match seen yet.
    #[default]
    Idle,
    /// On the loading screen: the lobby is known, nobody is seated yet. The map's units
    /// already appear.
    Loading {
        lobby: Option<Lobby>,
        units: Units,
    },
    Playing(Roster),
    /// The end-of-match scoreboard was written; the final save may still come.
    Ended(Roster),
}

impl Game {
    /// Takes the next input.
    ///
    /// # Errors
    ///
    /// When the input does not fit the match as it stands; the game is left as it was.
    pub fn on(&mut self, input: Input) -> Result<(), TransitionError> {
        match input {
            Input::NewMatch(lobby) => {
                self.state = State::Loading {
                    lobby,
                    units: Units::default(),
                };
                Ok(())
            }
            Input::Tracker { at, event } => self.on_event(at, event),
            Input::Accounts(accounts) => {
                self.accounts = accounts;
                Ok(())
            }
            Input::Save(save) => match &mut self.state {
                State::Idle | State::Loading { .. } => Err(TransitionError::ForeignSave),
                State::Playing(roster) | State::Ended(roster) => roster.record(&save),
            },
        }
    }

    fn on_event(&mut self, at: GameLoop, event: TrackerEvent) -> Result<(), TransitionError> {
        match (&mut self.state, event) {
            (State::Idle, _) => Err(TransitionError::NoMatch),
            (State::Ended(_), TrackerEvent::Unit(_)) => Ok(()),
            (State::Ended(_), _) => Err(TransitionError::Over),
            (State::Loading { units, .. }, TrackerEvent::Unit(event)) => {
                units.on(at, event);
                Ok(())
            }
            (State::Loading { lobby, units }, TrackerEvent::PlayerInit { player, team, toon }) => {
                let mut roster = Roster::new(lobby.take(), mem::take(units));
                let seated = roster.seat(player, team, toon);
                self.state = State::Playing(roster);
                seated
            }
            (State::Loading { .. }, _) => Err(TransitionError::NotStarted),
            (State::Playing(roster), TrackerEvent::Unit(event)) => {
                roster.on_unit(at, event);
                Ok(())
            }
            (State::Playing(roster), TrackerEvent::MatchEnded) => {
                self.state = State::Ended(mem::take(roster));
                Ok(())
            }
            (State::Playing(roster), TrackerEvent::PlayerInit { player, team, toon }) => {
                roster.seat(player, team, toon)
            }
            (State::Playing(roster), TrackerEvent::PlayerSpawned { player, hero }) => {
                roster.spawn(at, player, hero)
            }
            (State::Playing(roster), TrackerEvent::TalentChosen { player, talent }) => {
                roster.pick(at, player, talent)
            }
            (State::Playing(roster), TrackerEvent::LevelUp { player, level }) => {
                roster.level_up(player, level)
            }
            (State::Playing(roster), TrackerEvent::PlayerDeath { victim, killers }) => {
                roster.death(at, victim, &killers)
            }
        }
    }

    /// What is known so far.
    #[must_use]
    pub fn snapshot(&self) -> Snapshot {
        let (phase, players) = match &self.state {
            State::Idle => (Phase::Idle, Vec::new()),
            State::Loading { lobby, .. } => (Phase::Loading, roster::listed(lobby.as_ref())),
            State::Playing(roster) => (Phase::Playing, roster.views()),
            State::Ended(roster) => (Phase::Ended, roster.views()),
        };
        Snapshot {
            phase,
            streamer: self.streamer(&players),
            players,
        }
    }

    /// The index of the one player whose account is on the streamer's machine.
    fn streamer(&self, players: &[PlayerView]) -> Option<u8> {
        let mut ours = players.iter().enumerate().filter_map(|(index, player)| {
            let toon = player.toon?;
            self.accounts.contains(&toon).then_some(index)
        });
        match (ours.next(), ours.next()) {
            (Some(index), None) => u8::try_from(index).ok(),
            _ => None,
        }
    }
}
