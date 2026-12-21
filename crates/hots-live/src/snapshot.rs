//! What is known of the match, as it is published: compact JSON, since a Twitch
//! extension message holds at most 5 KB.
//!
//! ```json
//! {"s":"playing","m":0,"p":[{"n":"Aestro","c":"CLAN","t":1,"a":"2-Hero-1-11700908",
//!   "h":"Muradin","l":12,"k":5,"d":2,"tl":["MuradinMasteryThunderburn"],
//!   "x":[12000,30000,0,15000,8000]}]}
//! ```
//!
//! `s` is the phase; `m` the streamer's index in `p`: the one player whose account has
//! a folder on the streamer's machine (left out while loading, for an observed match,
//! and when there is not exactly one); `p` the players in id order: `n` name (without
//! the BattleTag number), `c` clan, `t` team (1 or 2), `a` account handle, `h` hero,
//! `l` level, `k` takedowns, `d` deaths, `tl` talents in pick order, `x` totals from
//! the last rejoin save (hero damage, siege damage, healing, damage taken,
//! experience). A key that is not known yet, or is 0 or empty, is left out.

use serde::{Serialize, Serializer};

use crate::player::Team;
use crate::save::PlayerStats;
use crate::toon::ToonHandle;

/// Where the match stands.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    /// No match seen yet.
    #[default]
    Idle,
    /// On the loading screen: only the lobby's names are known.
    Loading,
    /// The match runs.
    Playing,
    /// The match is over.
    Ended,
}

/// What is known of the match.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Snapshot {
    /// Where the match stands.
    #[serde(rename = "s")]
    pub phase: Phase,
    /// The streamer's index in [`players`](Self::players): the one player whose account
    /// has a folder on the streamer's machine.
    #[serde(rename = "m", skip_serializing_if = "Option::is_none")]
    pub streamer: Option<u8>,
    /// The players, in id order (while loading, in lobby order: the same).
    #[serde(rename = "p")]
    pub players: Vec<PlayerView>,
}

/// What is known of a player.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct PlayerView {
    /// Their name, without the BattleTag number.
    #[serde(rename = "n", skip_serializing_if = "Option::is_none")]
    pub name: Option<Box<str>>,
    /// Their clan tag.
    #[serde(rename = "c", skip_serializing_if = "Option::is_none")]
    pub clan: Option<Box<str>>,
    /// Their team.
    #[serde(rename = "t", skip_serializing_if = "Option::is_none")]
    pub team: Option<Team>,
    /// Their account, which Heroes Profile keys its player pages by.
    #[serde(rename = "a", skip_serializing_if = "Option::is_none")]
    pub toon: Option<ToonHandle>,
    /// Their hero's internal name.
    #[serde(rename = "h", skip_serializing_if = "Option::is_none")]
    pub hero: Option<Box<str>>,
    /// Their hero's level.
    #[serde(rename = "l", skip_serializing_if = "is_zero")]
    pub level: u8,
    /// Their talents' internal names, in pick order.
    #[serde(rename = "tl", skip_serializing_if = "Vec::is_empty")]
    pub talents: Vec<Box<str>>,
    /// Enemy heroes they took down, alone or with others.
    #[serde(rename = "k", skip_serializing_if = "is_zero")]
    pub takedowns: u16,
    /// Times their hero died.
    #[serde(rename = "d", skip_serializing_if = "is_zero")]
    pub deaths: u16,
    /// Their totals as of the last rejoin save.
    #[serde(rename = "x", skip_serializing_if = "Option::is_none")]
    pub stats: Option<PlayerStats>,
}

fn is_zero<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

/// As the tracker stream numbers teams: 1 or 2.
impl Serialize for Team {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_i64(i64::from(*self))
    }
}

/// As the game writes it, `2-Hero-1-11700908`.
impl Serialize for ToonHandle {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

/// As `[hero damage, siege damage, healing, damage taken, experience]`.
impl Serialize for PlayerStats {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        [
            self.hero_damage,
            self.siege_damage,
            self.healing,
            self.damage_taken,
            self.experience,
        ]
        .serialize(serializer)
    }
}
