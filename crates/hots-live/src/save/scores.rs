//! `save.ioSync22`: a record of running totals for each player slot.
//!
//! The records sit 5 to 18 KB apart amid other game state, so they are found by the
//! 16 bytes the game writes in front of each, not by position. Stats are little-endian
//! `i64`s at fixed offsets from a record's base, 104 bytes past those 16 bytes; some
//! are in 20.12 fixed point.

use crate::player::PlayerId;

use super::SaveError;

/// One record for each of the engine's player slots, 0 to 15.
const SLOTS: usize = 16;
/// The first 8 of the 16 bytes in front of a record.
const ANCHOR_HEAD: [u8; 8] = [0, 0, 0, 0x0C, 0, 0, 0, 0];
/// The last 7 of them. The byte between varies between game builds (0xC3, 0xC4 and
/// 0xC5 seen), so the anchor matches any byte there.
const ANCHOR_TAIL: [u8; 7] = [0, 0, 0, 0x20, 0, 0, 0];
const ANCHOR_LEN: usize = 16;
/// Where a record's base is, past the start of its anchor.
const BASE: usize = 104;
/// The scale of a 20.12 fixed-point stat.
const FIXED_ONE: i64 = 4096;

/// A stat: its name, its offset from the record's base, and whether it is fixed point.
struct Stat {
    name: &'static str,
    offset: isize,
    fixed: bool,
}

const TAKEDOWNS: Stat = Stat {
    name: "Takedowns",
    offset: -88,
    fixed: true,
};
const DEATHS: Stat = Stat {
    name: "Deaths",
    offset: -80,
    fixed: true,
};
const SELF_HEALING: Stat = Stat {
    name: "SelfHealing",
    offset: -72,
    fixed: false,
};
const HEALING: Stat = Stat {
    name: "Healing",
    offset: -64,
    fixed: true,
};
const HERO_DAMAGE: Stat = Stat {
    name: "HeroDamage",
    offset: 0,
    fixed: false,
};
const SIEGE_DAMAGE: Stat = Stat {
    name: "SiegeDamage",
    offset: 16,
    fixed: false,
};
const SOLO_KILLS: Stat = Stat {
    name: "SoloKill",
    offset: 56,
    fixed: true,
};
const EXPERIENCE: Stat = Stat {
    name: "ExperienceContribution",
    offset: 88,
    fixed: false,
};
const DAMAGE_TAKEN: Stat = Stat {
    name: "DamageTaken",
    offset: 184,
    fixed: false,
};

/// A player's running totals.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct PlayerStats {
    /// Damage dealt to heroes.
    pub hero_damage: u32,
    /// Damage dealt to minions, mercenaries, summons and structures.
    pub siege_damage: u32,
    /// Healing done to allied heroes (whole points).
    pub healing: u32,
    /// Damage taken from enemies.
    pub damage_taken: u32,
    /// Experience contributed to the team.
    pub experience: u32,
    /// Healing done to themselves.
    pub self_healing: u32,
}

/// A player's kills and deaths.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Score {
    /// Enemy heroes killed by their own blow.
    pub solo_kills: u16,
    /// Enemy heroes they took down, alone or with others.
    pub takedowns: u16,
    /// Times their hero died.
    pub deaths: u16,
}

/// The records of a score file, one per slot.
pub(super) struct Records<'a> {
    scores: &'a [u8],
    bases: [usize; SLOTS],
}

/// A player's record.
pub(super) struct Record<'a> {
    scores: &'a [u8],
    base: usize,
    player: PlayerId,
}

impl<'a> Records<'a> {
    /// Finds the records: exactly one per slot, or the file is not what it seems.
    pub(super) fn find(scores: &'a [u8]) -> Result<Self, SaveError> {
        let bases: Vec<usize> = scores
            .windows(ANCHOR_LEN)
            .enumerate()
            .filter(|(_, window)| {
                window.starts_with(&ANCHOR_HEAD) && window.ends_with(&ANCHOR_TAIL)
            })
            .map(|(at, _)| at + BASE)
            .collect();
        let bases = <[usize; SLOTS]>::try_from(bases)
            .map_err(|bases| SaveError::Records { found: bases.len() })?;
        Ok(Self { scores, bases })
    }

    /// The record of `player`: the slot of their id.
    #[expect(
        clippy::indexing_slicing,
        reason = "a player id is at most 15, the last of the 16 slots"
    )]
    pub(super) fn of(&self, player: PlayerId) -> Record<'a> {
        Record {
            scores: self.scores,
            base: self.bases[usize::from(player.get())],
            player,
        }
    }
}

impl Record<'_> {
    pub(super) fn stats(&self) -> Result<PlayerStats, SaveError> {
        Ok(PlayerStats {
            hero_damage: self.stat(&HERO_DAMAGE)?,
            siege_damage: self.stat(&SIEGE_DAMAGE)?,
            healing: self.stat(&HEALING)?,
            damage_taken: self.stat(&DAMAGE_TAKEN)?,
            experience: self.stat(&EXPERIENCE)?,
            self_healing: self.stat(&SELF_HEALING)?,
        })
    }

    pub(super) fn score(&self) -> Result<Score, SaveError> {
        Ok(Score {
            solo_kills: self.stat(&SOLO_KILLS)?,
            takedowns: self.stat(&TAKEDOWNS)?,
            deaths: self.stat(&DEATHS)?,
        })
    }

    fn stat<T: TryFrom<i64>>(&self, stat: &Stat) -> Result<T, SaveError> {
        let short = || SaveError::ShortRecord {
            player: self.player,
        };
        let at = self
            .base
            .checked_add_signed(stat.offset)
            .ok_or_else(short)?;
        let bytes = self
            .scores
            .get(at..)
            .and_then(<[u8]>::first_chunk)
            .ok_or_else(short)?;
        let raw = i64::from_le_bytes(*bytes);
        let value = if stat.fixed { raw / FIXED_ONE } else { raw };
        T::try_from(value).map_err(|_| SaveError::Stat {
            player: self.player,
            stat: stat.name,
            value: raw,
        })
    }
}
