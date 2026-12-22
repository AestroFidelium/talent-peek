//! What is known of the match, as it is published: compact JSON, since a Twitch
//! extension message holds at most 5 KB.
//!
//! ```json
//! {"s":"playing","m":0,"p":[{"n":"Aestro","c":"CLAN","t":1,"a":"2-Hero-1-11700908",
//!   "h":"Muradin","l":12,"k":5,"sk":2,"d":2,"tl":["MuradinMasteryThunderburn"],
//!   "x":[12000,30000,0,15000,8000,9000],"v":["VehicleDragon",12],"q":[[0,0,45],[1,0,7.5]]}]}
//! ```
//!
//! `s` is the phase; `m` the streamer's index in `p`: the one player whose account has
//! a folder on the streamer's machine (left out while loading, for an observed match,
//! and when there is not exactly one); `p` the players in id order: `n` name (without
//! the BattleTag number), `c` clan, `t` team (1 or 2), `a` account handle, `h` hero,
//! `l` level, `k` takedowns, `sk` solo kills (the takedowns that are not assists), `d`
//! deaths, `tl` talents in pick order, `x` totals from the last rejoin save (hero
//! damage, siege damage, healing, damage taken, experience, self healing), `v` the
//! vehicle of the map's objective they steer now and how many upgrades it has, `q` how
//! far their quests are as of the last rejoin save. A key that is not known yet, or is 0 or
//! empty, is left out.
//!
//! `q` has a list for each of the hero and its talents that came with token counters: 0
//! for the hero or the talent's place in `tl`, from 1 on; then each counter's type, as far
//! as it is past the list's first in the game's list of behaviors, and its count. Which of
//! them is the quest's, if any, and what count it asks for, is in the game's data.
//!
//! The tracker stream does not show every killing blow, so `sk` may miss one until the
//! next rejoin save, which counts them all.

use serde::ser::SerializeSeq;
use serde::{Serialize, Serializer};

use crate::player::Team;
use crate::save::{Count, PlayerStats};
use crate::toon::ToonHandle;
use crate::tracker::Vehicle;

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
    /// Enemy heroes killed by their own blow, as far as known.
    #[serde(rename = "sk", skip_serializing_if = "is_zero")]
    pub solo_kills: u16,
    /// Times their hero died.
    #[serde(rename = "d", skip_serializing_if = "is_zero")]
    pub deaths: u16,
    /// Their totals as of the last rejoin save.
    #[serde(rename = "x", skip_serializing_if = "Option::is_none")]
    pub stats: Option<PlayerStats>,
    /// The vehicle they steer in place of their hero.
    #[serde(rename = "v", skip_serializing_if = "Option::is_none")]
    pub vehicle: Option<Ride>,
    /// The token counters their hero and its talents came with, as of the last rejoin
    /// save.
    #[serde(rename = "q", skip_serializing_if = "Vec::is_empty")]
    pub counters: Vec<Added>,
}

/// The token counters a hero or a talent came with: a quest has one, and some a few more.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Added {
    /// What came with them.
    pub origin: Origin,
    /// Each counter's type, as far as it is past the first one's in the game's list of
    /// behaviors, and its count.
    pub counts: Box<[(u16, Count)]>,
}

/// What a counter came with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// The hero: a quest it has from the start.
    Hero,
    /// The talent at this index of [`talents`](PlayerView::talents).
    Talent(u8),
}

/// A player's go in a vehicle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Ride {
    /// The vehicle.
    pub vehicle: Vehicle,
    /// How many upgrades the map gave it.
    pub level: u16,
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

/// As `[unit type, upgrades]`.
impl Serialize for Ride {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        (self.vehicle.unit(), self.level).serialize(serializer)
    }
}

/// As `[origin, type, count, type, count, …]`, the origin 0 for the hero, else the talent's
/// index + 1.
impl Serialize for Added {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut list = serializer.serialize_seq(Some(1 + 2 * self.counts.len()))?;
        list.serialize_element(&match self.origin {
            Origin::Hero => 0,
            Origin::Talent(index) => u16::from(index) + 1,
        })?;
        for (kind, count) in &self.counts {
            list.serialize_element(kind)?;
            list.serialize_element(count)?;
        }
        list.end()
    }
}

/// As `[hero damage, siege damage, healing, damage taken, experience, self healing]`.
impl Serialize for PlayerStats {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        [
            self.hero_damage,
            self.siege_damage,
            self.healing,
            self.damage_taken,
            self.experience,
            self.self_healing,
        ]
        .serialize(serializer)
    }
}
