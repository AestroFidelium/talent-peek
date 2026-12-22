//! The tracker events this crate follows.

use crate::format::versioned::Value;
use crate::player::{PlayerId, Team};
use crate::toon::ToonHandle;

use super::Frame;
use super::unit::{self, UnitEvent};

/// `SStatGameEvent`: a named event with string, integer and fixed-point data.
const STAT_EVENT: i64 = 10;
/// `SScoreResultEvent`: the scoreboard. The game writes it as the match ends, and at
/// times also mid-match (seen a minute in), with every level still 0.
const SCORE_RESULT: i64 = 11;

/// What happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrackerEvent {
    /// A player takes their slot, at the very start.
    PlayerInit {
        /// Who.
        player: PlayerId,
        /// Their team.
        team: Team,
        /// Their account; `None` when the handle is no account (a computer player).
        toon: Option<ToonHandle>,
    },
    /// A player's hero appears on the map for the first time.
    PlayerSpawned {
        /// Whose hero.
        player: PlayerId,
        /// The hero's internal name, e.g. `Muradin`, `Barbarian` (Sonya).
        hero: Box<str>,
    },
    /// A player picks a talent.
    TalentChosen {
        /// Who.
        player: PlayerId,
        /// The talent's internal name, e.g. `MuradinGiveEmTheAxeExecutioner60DamageBonus`.
        talent: Box<str>,
    },
    /// A player's hero reaches a level.
    LevelUp {
        /// Whose hero.
        player: PlayerId,
        /// The level reached.
        level: u8,
    },
    /// A hero dies.
    PlayerDeath {
        /// Whose hero.
        victim: PlayerId,
        /// The players credited with the takedown, in id order, each once.
        killers: Box<[PlayerId]>,
    },
    /// Something happens to a unit. The map's units appear before the first player takes
    /// their slot, and some still die after the match is over.
    Unit(UnitEvent),
    /// The match is over: the scoreboard was written with the levels filled in.
    MatchEnded,
}

/// A followed event whose data is missing or out of range.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EventError {
    /// A datum the event always has is not there (or is not text where text belongs).
    #[error("{event} has no {key}")]
    Missing {
        /// The event.
        event: &'static str,
        /// The datum.
        key: &'static str,
    },
    /// A datum is out of range.
    #[error("{event} has {key} {value}, out of range")]
    Invalid {
        /// The event.
        event: &'static str,
        /// The datum.
        key: &'static str,
        /// Its value.
        value: i64,
    },
}

impl TrackerEvent {
    /// The event in `frame`, or `None` when it is one this crate does not follow.
    ///
    /// # Errors
    ///
    /// When it is one this crate follows but its data is missing or out of range.
    pub fn decode(frame: &Frame) -> Result<Option<Self>, EventError> {
        match frame.id() {
            id @ (unit::BORN | unit::DIED | unit::OWNER_CHANGE | unit::UPGRADE) => {
                Ok(UnitEvent::decode(id, frame.event())?.map(TrackerEvent::Unit))
            }
            SCORE_RESULT => score_result(frame.event()),
            STAT_EVENT => {
                let event = frame.event();
                match event.field(0).and_then(Value::as_blob) {
                    Some(b"PlayerInit") => player_init(&Stat::new("PlayerInit", event)),
                    Some(b"PlayerSpawned") => player_spawned(&Stat::new("PlayerSpawned", event)),
                    Some(b"TalentChosen") => talent_chosen(&Stat::new("TalentChosen", event)),
                    Some(b"LevelUp") => level_up(&Stat::new("LevelUp", event)),
                    Some(b"PlayerDeath") => player_death(&Stat::new("PlayerDeath", event)),
                    _ => return Ok(None),
                }
                .map(Some)
            }
            _ => Ok(None),
        }
    }
}

/// The end of the match, if this scoreboard is the one written then: a mid-match
/// one has every level at 0.
fn score_result(event: &Value) -> Result<Option<TrackerEvent>, EventError> {
    // { 0: [ column: { 0: name, 1: [ slot: [ { 0: value, 1: time } ] ] } ] }
    let levels = event
        .field(0)
        .and_then(Value::as_array)
        .unwrap_or_default()
        .iter()
        .find(|column| column.field(0).and_then(Value::as_blob) == Some(b"Level"))
        .and_then(|column| column.field(1)?.as_array())
        .ok_or(EventError::Missing {
            event: "ScoreResult",
            key: "Level",
        })?;
    let reached = levels
        .iter()
        .filter_map(|slot| slot.as_array()?.first()?.field(0)?.as_int())
        .any(|level| level > 0);
    Ok(reached.then_some(TrackerEvent::MatchEnded))
}

fn player_init(stat: &Stat<'_>) -> Result<TrackerEvent, EventError> {
    let team = stat.int("Team")?;
    Ok(TrackerEvent::PlayerInit {
        player: stat.player("PlayerID")?,
        team: Team::try_from(team).map_err(|_| stat.invalid("Team", team))?,
        toon: stat
            .text("ToonHandle")
            .ok()
            .and_then(|toon| toon.parse().ok()),
    })
}

fn player_spawned(stat: &Stat<'_>) -> Result<TrackerEvent, EventError> {
    let unit = stat.text("Hero")?;
    Ok(TrackerEvent::PlayerSpawned {
        player: stat.player("PlayerID")?,
        hero: unit.strip_prefix("Hero").unwrap_or(unit).into(),
    })
}

fn talent_chosen(stat: &Stat<'_>) -> Result<TrackerEvent, EventError> {
    Ok(TrackerEvent::TalentChosen {
        player: stat.player("PlayerID")?,
        talent: stat.text("PurchaseName")?.into(),
    })
}

fn level_up(stat: &Stat<'_>) -> Result<TrackerEvent, EventError> {
    let level = stat.int("Level")?;
    Ok(TrackerEvent::LevelUp {
        player: stat.player("PlayerID")?,
        level: u8::try_from(level).map_err(|_| stat.invalid("Level", level))?,
    })
}

fn player_death(stat: &Stat<'_>) -> Result<TrackerEvent, EventError> {
    let mut killers = stat
        .ints("KillingPlayer")
        .map(|id| PlayerId::try_from(id).map_err(|_| stat.invalid("KillingPlayer", id)))
        .collect::<Result<Vec<_>, _>>()?;
    killers.sort_unstable();
    killers.dedup();
    Ok(TrackerEvent::PlayerDeath {
        victim: stat.player("PlayerID")?,
        killers: killers.into(),
    })
}

/// A stat event's data: field 1 holds its strings, field 2 its integers, each as
/// `{0: {0: key}, 1: value}` entries.
struct Stat<'a> {
    name: &'static str,
    event: &'a Value,
}

impl<'a> Stat<'a> {
    fn new(name: &'static str, event: &'a Value) -> Self {
        Self { name, event }
    }

    fn entries(&self, field: i64, key: &str) -> impl Iterator<Item = &'a Value> {
        self.event
            .field(field)
            .and_then(Value::as_array)
            .unwrap_or_default()
            .iter()
            .filter(move |entry| {
                entry
                    .field(0)
                    .and_then(|k| k.field(0))
                    .and_then(Value::as_blob)
                    == Some(key.as_bytes())
            })
            .filter_map(|entry| entry.field(1))
    }

    fn missing(&self, key: &'static str) -> EventError {
        EventError::Missing {
            event: self.name,
            key,
        }
    }

    fn invalid(&self, key: &'static str, value: i64) -> EventError {
        EventError::Invalid {
            event: self.name,
            key,
            value,
        }
    }

    fn text(&self, key: &'static str) -> Result<&'a str, EventError> {
        self.entries(1, key)
            .find_map(Value::as_str)
            .ok_or_else(|| self.missing(key))
    }

    fn ints(&self, key: &str) -> impl Iterator<Item = i64> {
        self.entries(2, key).filter_map(Value::as_int)
    }

    fn int(&self, key: &'static str) -> Result<i64, EventError> {
        self.ints(key).next().ok_or_else(|| self.missing(key))
    }

    fn player(&self, key: &'static str) -> Result<PlayerId, EventError> {
        let id = self.int(key)?;
        PlayerId::try_from(id).map_err(|_| self.invalid(key, id))
    }
}
