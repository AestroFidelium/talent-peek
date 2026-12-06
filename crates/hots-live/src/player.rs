//! Who is who in a match: player ids and teams, as the tracker stream numbers them.

use std::num::NonZeroU8;

/// A player's id in a match: 1 and up, in lobby slot order. The tracker stream's
/// `PlayerID`; the rejoin save keeps its records in the same order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlayerId(NonZeroU8);

impl PlayerId {
    /// The highest id. The engine has 16 player slots, 0 to 15, and slot 0 holds the
    /// map's neutral units; the rejoin save keeps a record for each slot.
    pub const MAX: u8 = 15;

    /// The id `id`, if it is 1 to [`Self::MAX`].
    #[must_use]
    pub fn new(id: u8) -> Option<Self> {
        NonZeroU8::new(id)
            .filter(|id| id.get() <= Self::MAX)
            .map(Self)
    }

    /// The id as a number.
    #[must_use]
    pub fn get(self) -> u8 {
        self.0.get()
    }
}

/// A number that is not a [`PlayerId`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("{0} is not a player id (1 to {max})", max = PlayerId::MAX)]
pub struct PlayerIdError(i64);

impl TryFrom<i64> for PlayerId {
    type Error = PlayerIdError;

    fn try_from(id: i64) -> Result<Self, Self::Error> {
        u8::try_from(id)
            .ok()
            .and_then(Self::new)
            .ok_or(PlayerIdError(id))
    }
}

/// One of the two teams, as the game data names them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Team {
    /// Team 1, on the left of the map.
    Order,
    /// Team 2, on the right of the map.
    Chaos,
}

/// A number that is not a [`Team`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("{0} is not a team (1 or 2)")]
pub struct TeamError(i64);

impl TryFrom<i64> for Team {
    type Error = TeamError;

    /// The tracker stream's numbering: 1 and 2.
    fn try_from(team: i64) -> Result<Self, Self::Error> {
        match team {
            1 => Ok(Self::Order),
            2 => Ok(Self::Chaos),
            other => Err(TeamError(other)),
        }
    }
}

impl From<Team> for i64 {
    fn from(team: Team) -> Self {
        match team {
            Team::Order => 1,
            Team::Chaos => 2,
        }
    }
}
