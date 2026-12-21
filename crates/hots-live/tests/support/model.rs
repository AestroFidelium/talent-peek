//! The reference the core is checked against: the snapshot kept up the plainest way.

use std::collections::{BTreeMap, BTreeSet};

use hots_live::game::{Input, TransitionError};
use hots_live::lobby::Lobby;
use hots_live::player::PlayerId;
use hots_live::snapshot::{Phase, PlayerView, Snapshot};
use hots_live::toon::ToonHandle;
use hots_live::tracker::TrackerEvent;

use crate::game_support::{Step, Whose};
use crate::save_support::{Seated, rejoin_save};

/// The reference: the snapshot kept up the plainest way.
#[derive(Default)]
pub(crate) struct Model {
    phase: Phase,
    lobby: Option<Lobby>,
    seated: BTreeMap<PlayerId, PlayerView>,
    /// Kept from match to match.
    accounts: BTreeSet<ToonHandle>,
}

impl Model {
    pub(crate) fn snapshot(&self) -> Snapshot {
        let players = match self.phase {
            Phase::Idle => vec![],
            Phase::Loading => self
                .lobby
                .iter()
                .flat_map(Lobby::players)
                .map(|player| PlayerView {
                    name: Some(player.battle_tag().name().into()),
                    clan: player.clan().map(Into::into),
                    ..PlayerView::default()
                })
                .collect(),
            Phase::Playing | Phase::Ended => self.seated.values().cloned().collect(),
        };
        // The streamer: the one player whose account has a folder on this machine.
        let ours: Vec<usize> = players
            .iter()
            .enumerate()
            .filter(|(_, p)| p.toon.is_some_and(|toon| self.accounts.contains(&toon)))
            .map(|(index, _)| index)
            .collect();
        Snapshot {
            phase: self.phase,
            streamer: match ours[..] {
                [index] => Some(u8::try_from(index).unwrap()),
                _ => None,
            },
            players,
        }
    }

    /// The input for `step` and what it should come to; the model takes it in.
    pub(crate) fn step(&mut self, step: &Step) -> (Input, Result<(), TransitionError>) {
        match step {
            Step::NewMatch { lobby } => {
                let lobby = lobby.as_ref().map(|l| Lobby::parse(&l.write()).unwrap());
                *self = Self {
                    phase: Phase::Loading,
                    lobby: lobby.clone(),
                    seated: BTreeMap::new(),
                    accounts: std::mem::take(&mut self.accounts),
                };
                (Input::NewMatch(lobby), Ok(()))
            }
            Step::Accounts { accounts } => {
                self.accounts = accounts.iter().map(|a| a.toon()).collect();
                (Input::Accounts(self.accounts.clone()), Ok(()))
            }
            Step::Event(event) => {
                let event = event.decoded();
                let result = self.event(&event);
                (Input::Tracker(event), result)
            }
            Step::Save { whose, totals } => {
                let mut seated: Vec<Seated> = self
                    .seated
                    .iter()
                    .zip(totals)
                    .map(|((&player, view), &totals)| Seated {
                        player,
                        toon: view.toon,
                        totals,
                    })
                    .collect();
                let ours = matches!(whose, Whose::ThisMatch) && !seated.is_empty();
                let result = if ours && matches!(self.phase, Phase::Playing | Phase::Ended) {
                    for (view, seat) in self.seated.values_mut().zip(&seated) {
                        view.stats = Some(seat.totals.expected());
                    }
                    Ok(())
                } else {
                    Err(TransitionError::ForeignSave)
                };
                if !ours {
                    seated.push(Seated {
                        player: PlayerId::new(4).unwrap(),
                        toon: None,
                        totals: totals[3],
                    });
                }
                (Input::Save(rejoin_save(&seated)), result)
            }
        }
    }

    fn view(&mut self, id: PlayerId) -> Result<&mut PlayerView, TransitionError> {
        self.seated
            .get_mut(&id)
            .ok_or(TransitionError::UnknownPlayer(id))
    }

    fn event(&mut self, event: &TrackerEvent) -> Result<(), TransitionError> {
        match self.phase {
            Phase::Idle => return Err(TransitionError::NoMatch),
            Phase::Ended => return Err(TransitionError::Over),
            Phase::Loading if !matches!(event, TrackerEvent::PlayerInit { .. }) => {
                return Err(TransitionError::NotStarted);
            }
            Phase::Loading | Phase::Playing => {}
        }
        match event {
            TrackerEvent::PlayerInit { player, team, toon } => {
                if self.seated.contains_key(player) {
                    return Err(TransitionError::SeatedTwice(*player));
                }
                let listed = self
                    .lobby
                    .as_ref()
                    .and_then(|l| l.players().get(usize::from(player.get()) - 1));
                let view = PlayerView {
                    name: listed.map(|p| p.battle_tag().name().into()),
                    clan: listed.and_then(|p| p.clan()).map(Into::into),
                    team: Some(*team),
                    toon: *toon,
                    ..PlayerView::default()
                };
                self.seated.insert(*player, view);
                self.phase = Phase::Playing;
            }
            TrackerEvent::PlayerSpawned { player, hero } => {
                self.view(*player)?.hero = Some(hero.clone());
            }
            TrackerEvent::TalentChosen { player, talent } => {
                self.view(*player)?.talents.push(talent.clone());
            }
            TrackerEvent::LevelUp { player, level } => self.view(*player)?.level = *level,
            TrackerEvent::PlayerDeath { victim, killers } => {
                for id in std::iter::once(victim).chain(killers) {
                    self.view(*id)?;
                }
                self.view(*victim)?.deaths += 1;
                for killer in killers {
                    self.view(*killer)?.takedowns += 1;
                }
            }
            TrackerEvent::MatchEnded => self.phase = Phase::Ended,
        }
        Ok(())
    }
}
