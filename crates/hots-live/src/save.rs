//! The rejoin save, `Saves/Rejoin/<hash>.StormSave`: the game writes a new one about
//! every 90 seconds of a match, and once more as the match ends, so a player who drops
//! can rejoin. It holds what the tracker stream lacks: each player's running totals.
//!
//! The save is an MPQ archive. `save.details` lists the players with their accounts
//! and slots; `save.ioSync22` holds a record of totals for each of the engine's 16
//! player slots, in slot order. `save.ioSync34` holds the counters of the players' quests.

mod counters;
mod details;
mod scores;

use crate::format::mpq::{Archive, MpqError};
use crate::player::PlayerId;
use crate::toon::ToonHandle;

pub use counters::{Count, Counters, CountersError};
pub use scores::{PlayerStats, Score};

/// One seated player of a save.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SavePlayer {
    /// Their id, as the tracker stream numbers them.
    pub player: PlayerId,
    /// Their account; `None` for a computer player.
    pub toon: Option<ToonHandle>,
    /// Their totals so far.
    pub stats: PlayerStats,
    /// Their kills and deaths so far.
    pub score: Score,
}

/// The players of a rejoin save, with their totals at the time it was written.
///
/// ```no_run
/// use hots_live::format::mpq::Archive;
/// use hots_live::save::RejoinSave;
///
/// let archive = Archive::open(std::fs::read("0x1A5167E6.StormSave")?)?;
/// for player in RejoinSave::read(&archive)?.players() {
///     println!("{}: {} hero damage", player.player.get(), player.stats.hero_damage);
/// }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RejoinSave {
    players: Box<[SavePlayer]>,
    counters: Option<Counters>,
}

/// Why a save could not be read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SaveError {
    /// The archive, or a file in it, could not be read.
    #[error(transparent)]
    Archive(#[from] MpqError),
    /// `save.details` does not list the players, each once, with their slots.
    #[error("save.details does not list the players with their slots")]
    Details,
    /// `save.ioSync22` does not have exactly one record per player slot.
    #[error("save.ioSync22 has {found} player records, not 16")]
    Records {
        /// How many it has.
        found: usize,
    },
    /// A record ends before its last stat, at the end of the file.
    #[error("the record of player {} is cut off", player.get())]
    ShortRecord {
        /// Whose record.
        player: PlayerId,
    },
    /// A stat is out of range: the record is not laid out as expected.
    #[error("player {} has {stat} {value}, out of range", player.get())]
    Stat {
        /// Whose stat.
        player: PlayerId,
        /// Which.
        stat: &'static str,
        /// Its value.
        value: i64,
    },
}

impl RejoinSave {
    /// Reads the save's two files out of its archive.
    ///
    /// # Errors
    ///
    /// When a file is missing or cannot be read, or as [`RejoinSave::parse`].
    pub fn read(archive: &Archive) -> Result<Self, SaveError> {
        let details = archive.read_file("save.details")?;
        let scores = archive.read_file("save.ioSync22")?;
        Self::parse(&details, &scores)
    }

    /// Reads the players from `save.details` and their totals from `save.ioSync22`.
    ///
    /// # Errors
    ///
    /// When either file is not laid out as the game writes it.
    pub fn parse(details: &[u8], scores: &[u8]) -> Result<Self, SaveError> {
        let seats = details::seats(details)?;
        let records = scores::Records::find(scores)?;
        let players = seats
            .into_iter()
            .map(|(player, toon)| {
                let record = records.of(player);
                Ok(SavePlayer {
                    player,
                    toon,
                    stats: record.stats()?,
                    score: record.score()?,
                })
            })
            .collect::<Result<_, SaveError>>()?;
        Ok(Self {
            players,
            counters: None,
        })
    }

    /// The save with its [`Counters`], which are read apart: the totals do not need them.
    #[must_use]
    pub fn with_counters(self, counters: Counters) -> Self {
        Self {
            counters: Some(counters),
            ..self
        }
    }

    /// The counters of the players' quests, if they were read.
    #[must_use]
    pub fn counters(&self) -> Option<&Counters> {
        self.counters.as_ref()
    }

    /// The seated players, in id order.
    #[must_use]
    pub fn players(&self) -> &[SavePlayer] {
        &self.players
    }
}
