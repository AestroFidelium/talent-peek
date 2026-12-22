//! The seated players of a match and what happened to each.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use crate::lobby::{Lobby, LobbyPlayer};
use crate::player::{PlayerId, Team};
use crate::save::{Counters, PlayerStats, RejoinSave, Score};
use crate::snapshot::{Added, Origin, PlayerView};
use crate::toon::ToonHandle;
use crate::tracker::{GameLoop, UnitEvent};

use super::TransitionError;
use super::units::Units;

/// The players the tracker stream seated, by id, with the lobby that names them.
#[derive(Debug, Clone, Default)]
pub(super) struct Roster {
    lobby: Option<Lobby>,
    players: BTreeMap<PlayerId, Player>,
    units: Units,
    /// The last save's.
    counters: Counters,
}

#[derive(Debug, Clone)]
struct Player {
    team: Team,
    toon: Option<ToonHandle>,
    hero: Option<Timed>,
    level: u8,
    talents: Vec<Timed>,
    takedowns: u16,
    /// Every death, in order: the credited player whose blow it was, if the stream
    /// showed one.
    deaths: Vec<Option<PlayerId>>,
    stats: Option<PlayerStats>,
    /// The last save's kills and deaths; the stream may be ahead of them, or behind.
    saved: Score,
}

/// A hero or a talent by its internal name, and when the player got it.
#[derive(Debug, Clone)]
struct Timed {
    name: Box<str>,
    at: GameLoop,
}

impl Timed {
    /// The counters among `counters` that came with it: the game adds them to `player` in
    /// the next game loop.
    fn added(&self, origin: Origin, player: PlayerId, counters: &Counters) -> Option<Added> {
        let counts = counters.added(player, self.at.after(1));
        (!counts.is_empty()).then_some(Added { origin, counts })
    }
}

impl Player {
    fn new(team: Team, toon: Option<ToonHandle>) -> Self {
        Self {
            team,
            toon,
            hero: None,
            level: 0,
            talents: Vec::new(),
            takedowns: 0,
            deaths: Vec::new(),
            stats: None,
            saved: Score::default(),
        }
    }

    /// The counters among `counters` that came with their hero and with each talent.
    fn added(&self, id: PlayerId, counters: &Counters) -> Vec<Added> {
        let hero = self.hero.iter().map(|hero| (Origin::Hero, hero));
        let talents = (0..=u8::MAX).map(Origin::Talent).zip(&self.talents);
        hero.chain(talents)
            .filter_map(|(origin, timed)| timed.added(origin, id, counters))
            .collect()
    }
}

/// The lobby's players, as views with nothing but their names.
pub(super) fn listed(lobby: Option<&Lobby>) -> Vec<PlayerView> {
    lobby
        .map(Lobby::players)
        .unwrap_or_default()
        .iter()
        .map(|player| named(Some(player)))
        .collect()
}

fn named(player: Option<&LobbyPlayer>) -> PlayerView {
    PlayerView {
        name: player.map(|p| p.battle_tag().name().into()),
        clan: player.and_then(LobbyPlayer::clan).map(Into::into),
        ..PlayerView::default()
    }
}

impl Roster {
    /// A roster with nobody seated yet.
    pub(super) fn new(lobby: Option<Lobby>, units: Units) -> Self {
        Self {
            lobby,
            players: BTreeMap::new(),
            units,
            counters: Counters::default(),
        }
    }

    fn player(&mut self, id: PlayerId) -> Result<&mut Player, TransitionError> {
        self.players
            .get_mut(&id)
            .ok_or(TransitionError::UnknownPlayer(id))
    }

    pub(super) fn seat(
        &mut self,
        player: PlayerId,
        team: Team,
        toon: Option<ToonHandle>,
    ) -> Result<(), TransitionError> {
        match self.players.entry(player) {
            Entry::Occupied(_) => Err(TransitionError::SeatedTwice(player)),
            Entry::Vacant(seat) => {
                seat.insert(Player::new(team, toon));
                Ok(())
            }
        }
    }

    pub(super) fn spawn(
        &mut self,
        at: GameLoop,
        player: PlayerId,
        hero: Box<str>,
    ) -> Result<(), TransitionError> {
        self.player(player)?.hero = Some(Timed { name: hero, at });
        Ok(())
    }

    pub(super) fn pick(
        &mut self,
        at: GameLoop,
        player: PlayerId,
        talent: Box<str>,
    ) -> Result<(), TransitionError> {
        self.player(player)?
            .talents
            .push(Timed { name: talent, at });
        Ok(())
    }

    pub(super) fn level_up(&mut self, player: PlayerId, level: u8) -> Result<(), TransitionError> {
        self.player(player)?.level = level;
        Ok(())
    }

    pub(super) fn on_unit(&mut self, at: GameLoop, event: UnitEvent) {
        self.units.on(at, event);
    }

    pub(super) fn death(
        &mut self,
        at: GameLoop,
        victim: PlayerId,
        killers: &[PlayerId],
    ) -> Result<(), TransitionError> {
        // Every player is checked first, so an event naming a stranger changes nothing.
        if let Some(&stranger) = std::iter::once(&victim)
            .chain(killers)
            .find(|id| !self.players.contains_key(id))
        {
            return Err(TransitionError::UnknownPlayer(stranger));
        }
        let blow = self.units.killer(victim, at);
        let credited = blow.filter(|killer| killers.contains(killer));
        self.player(victim)?.deaths.push(credited);
        for &killer in killers {
            let killer = self.player(killer)?;
            killer.takedowns = killer.takedowns.saturating_add(1);
        }
        Ok(())
    }

    /// Takes the totals of a save that seats exactly these players with these accounts.
    pub(super) fn record(&mut self, save: &RejoinSave) -> Result<(), TransitionError> {
        let seated = self.players.iter().map(|(&id, player)| (id, player.toon));
        if !save.players().iter().map(|p| (p.player, p.toon)).eq(seated) {
            return Err(TransitionError::ForeignSave);
        }
        for (player, saved) in self.players.values_mut().zip(save.players()) {
            player.stats = Some(saved.stats);
            player.saved = saved.score;
        }
        // Counters that did not read leave the ones before: a quest hardly ever loses any.
        if let Some(counters) = save.counters() {
            self.counters.clone_from(counters);
        }
        Ok(())
    }

    /// The solo kills of `player`: those the last save counts, and those among the
    /// deaths that came after it.
    fn solo_kills(&self, id: PlayerId, player: &Player) -> u16 {
        let since = self
            .players
            .values()
            .flat_map(|victim| victim.deaths.iter().skip(usize::from(victim.saved.deaths)))
            .filter(|killer| **killer == Some(id))
            .count();
        player.saved.solo_kills.saturating_add(saturated(since))
    }

    pub(super) fn views(&self) -> Vec<PlayerView> {
        self.players
            .iter()
            .map(|(&id, player)| {
                let listed = self
                    .lobby
                    .as_ref()
                    .and_then(|lobby| lobby.players().get(usize::from(id.get() - 1)));
                PlayerView {
                    team: Some(player.team),
                    toon: player.toon,
                    hero: player.hero.as_ref().map(|hero| hero.name.clone()),
                    level: player.level,
                    talents: player
                        .talents
                        .iter()
                        .map(|pick| pick.name.clone())
                        .collect(),
                    takedowns: player.takedowns.max(player.saved.takedowns),
                    solo_kills: self.solo_kills(id, player),
                    deaths: saturated(player.deaths.len()).max(player.saved.deaths),
                    stats: player.stats,
                    vehicle: self.units.ride(id),
                    counters: player.added(id, &self.counters),
                    ..named(listed)
                }
            })
            .collect()
    }
}

fn saturated(count: usize) -> u16 {
    u16::try_from(count).unwrap_or(u16::MAX)
}
