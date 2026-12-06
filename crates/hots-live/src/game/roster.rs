//! The seated players of a match and what happened to each.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use crate::lobby::{Lobby, LobbyPlayer};
use crate::player::{PlayerId, Team};
use crate::save::{PlayerStats, RejoinSave};
use crate::snapshot::PlayerView;
use crate::toon::ToonHandle;

use super::TransitionError;

/// The players the tracker stream seated, by id, with the lobby that names them.
#[derive(Debug, Clone, Default)]
pub(super) struct Roster {
    lobby: Option<Lobby>,
    players: BTreeMap<PlayerId, Player>,
}

#[derive(Debug, Clone)]
struct Player {
    team: Team,
    toon: Option<ToonHandle>,
    hero: Option<Box<str>>,
    level: u8,
    talents: Vec<Box<str>>,
    takedowns: u16,
    deaths: u16,
    stats: Option<PlayerStats>,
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
            deaths: 0,
            stats: None,
        }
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
    /// The roster once the first player is seated.
    pub(super) fn new(
        lobby: Option<Lobby>,
        player: PlayerId,
        team: Team,
        toon: Option<ToonHandle>,
    ) -> Self {
        Self {
            lobby,
            players: BTreeMap::from([(player, Player::new(team, toon))]),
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
        player: PlayerId,
        hero: Box<str>,
    ) -> Result<(), TransitionError> {
        self.player(player)?.hero = Some(hero);
        Ok(())
    }

    pub(super) fn pick(
        &mut self,
        player: PlayerId,
        talent: Box<str>,
    ) -> Result<(), TransitionError> {
        self.player(player)?.talents.push(talent);
        Ok(())
    }

    pub(super) fn level_up(&mut self, player: PlayerId, level: u8) -> Result<(), TransitionError> {
        self.player(player)?.level = level;
        Ok(())
    }

    pub(super) fn death(
        &mut self,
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
        let victim = self.player(victim)?;
        victim.deaths = victim.deaths.saturating_add(1);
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
        }
        Ok(())
    }

    pub(super) fn views(&self) -> Vec<PlayerView> {
        self.players
            .iter()
            .map(|(id, player)| {
                let listed = self
                    .lobby
                    .as_ref()
                    .and_then(|lobby| lobby.players().get(usize::from(id.get() - 1)));
                PlayerView {
                    team: Some(player.team),
                    toon: player.toon,
                    hero: player.hero.clone(),
                    level: player.level,
                    talents: player.talents.clone(),
                    takedowns: player.takedowns,
                    deaths: player.deaths,
                    stats: player.stats,
                    ..named(listed)
                }
            })
            .collect()
    }
}
