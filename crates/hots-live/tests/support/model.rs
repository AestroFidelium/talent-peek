//! The reference the core is checked against: the snapshot kept up the plainest way.

use std::collections::{BTreeMap, BTreeSet};

use hots_live::game::{Input, TransitionError};
use hots_live::lobby::Lobby;
use hots_live::player::PlayerId;
use hots_live::save::Score;
use hots_live::snapshot::{Added, Origin, Phase, PlayerView, Ride, Snapshot};
use hots_live::toon::ToonHandle;
use hots_live::tracker::{GameLoop, TrackerEvent, UnitEvent, UnitTag, Vehicle};

use crate::counters_support::{CounterScenario, added, counters};
use crate::game_support::{CounterStep, Moment, SavedCounters, Step, Whose};
use crate::save_support::{Seated, rejoin_save};

/// The reference: the snapshot kept up the plainest way.
#[derive(Default)]
pub(crate) struct Model {
    phase: Phase,
    lobby: Option<Lobby>,
    seated: BTreeMap<PlayerId, PlayerView>,
    now: GameLoop,
    /// Everything that happened to units, with its game loop.
    units: Vec<(GameLoop, UnitEvent)>,
    /// Every hero death in order: whose, and the player whose blow it was.
    deaths: Vec<(PlayerId, Option<PlayerId>)>,
    /// The kills and deaths of the last save.
    saved: BTreeMap<PlayerId, Score>,
    /// When each hero appeared.
    spawned: BTreeMap<PlayerId, GameLoop>,
    /// When each player picked their talents, in order.
    picked: BTreeMap<PlayerId, Vec<GameLoop>>,
    /// The counters of the last save whose counters could be read.
    counters: Vec<CounterScenario>,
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
            Phase::Playing | Phase::Ended => self
                .seated
                .iter()
                .map(|(&player, view)| self.view_of(player, view))
                .collect(),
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

    /// `view` with what follows from the logs.
    fn view_of(&self, player: PlayerId, view: &PlayerView) -> PlayerView {
        let saved = self.saved.get(&player).copied().unwrap_or_default();
        PlayerView {
            solo_kills: saved.solo_kills + self.solo_kills_since_the_save(player),
            takedowns: view.takedowns.max(saved.takedowns),
            deaths: view.deaths.max(saved.deaths),
            vehicle: self.ride(player),
            counters: self.added(player),
            ..view.clone()
        }
    }

    fn picks(&self, player: PlayerId) -> &[GameLoop] {
        self.picked.get(&player).map_or(&[], Vec::as_slice)
    }

    /// The counters added a game loop after the hero of `player` appeared, and after each
    /// of their picks.
    fn added(&self, player: PlayerId) -> Vec<Added> {
        let hero = self.spawned.get(&player).map(|&at| (Origin::Hero, at));
        let talents = (0..).map(Origin::Talent).zip(self.picks(player).to_vec());
        hero.into_iter()
            .chain(talents)
            .map(|(origin, at)| Added {
                origin,
                counts: added(&self.counters, player, at.after(1)).into(),
            })
            .filter(|added| !added.counts.is_empty())
            .collect()
    }

    /// The game loop a counter added at `moment` has.
    fn loop_of(&self, player: PlayerId, moment: Moment) -> u32 {
        let origin = match moment {
            Moment::Spawn => self.spawned.get(&player),
            Moment::Pick(n) => self.picks(player).get(n),
            Moment::Loop(at) => return at,
        };
        origin.map_or(0, |at| at.after(1).get())
    }

    /// The solo kills among the deaths the last save does not count yet.
    fn solo_kills_since_the_save(&self, player: PlayerId) -> u16 {
        let mut kills = 0;
        for victim in self.seated.keys() {
            let counted = self.saved.get(victim).map_or(0, |score| score.deaths);
            let of_victim = self.deaths.iter().filter(|(who, _)| who == victim);
            kills += of_victim
                .skip(usize::from(counted))
                .filter(|(_, killer)| *killer == Some(player))
                .count();
        }
        u16::try_from(kills).unwrap()
    }

    /// What unit `tag` was at the `at`-th unit event: what it was last born as.
    fn born_as(&self, tag: UnitTag, at: usize) -> Option<UnitEvent> {
        self.units[..at]
            .iter()
            .rev()
            .map(|(_, event)| *event)
            .find(|event| match event {
                UnitEvent::HeroBorn { unit, .. } | UnitEvent::VehicleBorn { unit, .. } => {
                    *unit == tag
                }
                _ => false,
            })
    }

    /// Who killed the hero unit of `victim` that last died, if it did so in this game
    /// loop or the one before.
    fn blow(&self, victim: PlayerId) -> Option<PlayerId> {
        let (at, killer) = (0..self.units.len()).rev().find_map(|n| {
            let (at, UnitEvent::Died { unit, killer }) = self.units[n] else {
                return None;
            };
            match self.born_as(unit, n)? {
                UnitEvent::HeroBorn { player, .. } if player == victim => Some((at, killer)),
                _ => None,
            }
        })?;
        killer.filter(|_| self.now.get() - at.get() <= 1)
    }

    /// The vehicle `player` took last, while nothing happened to it since.
    fn ride(&self, player: PlayerId) -> Option<Ride> {
        let (taken, tag, vehicle) = (0..self.units.len()).rev().find_map(|n| {
            let UnitEvent::OwnerChanged { unit, owner } = self.units[n].1 else {
                return None;
            };
            let vehicle = self.alive_vehicle(unit, n)?;
            (owner == Some(player)).then_some((n, unit, vehicle))
        })?;
        let left = self.units[taken + 1..]
            .iter()
            .any(|(_, event)| match event {
                UnitEvent::HeroBorn { unit, .. }
                | UnitEvent::VehicleBorn { unit, .. }
                | UnitEvent::OwnerChanged { unit, .. }
                | UnitEvent::Died { unit, .. } => *unit == tag,
                UnitEvent::VehicleUpgraded { .. } => false,
            });
        (!left).then(|| Ride {
            vehicle,
            level: self.level(player, vehicle),
        })
    }

    /// The vehicle `tag` is at the `at`-th unit event, if it is one that did not die.
    fn alive_vehicle(&self, tag: UnitTag, at: usize) -> Option<Vehicle> {
        let UnitEvent::VehicleBorn { vehicle, .. } = self.born_as(tag, at)? else {
            return None;
        };
        let since_birth = self.units[..at].iter().rev().take_while(
            |(_, event)| !matches!(event, UnitEvent::VehicleBorn { unit, .. } if *unit == tag),
        );
        let died = since_birth
            .into_iter()
            .any(|(_, event)| matches!(event, UnitEvent::Died { unit, .. } if *unit == tag));
        (!died).then_some(vehicle)
    }

    fn level(&self, who: PlayerId, what: Vehicle) -> u16 {
        self.units
            .iter()
            .map(|(_, event)| match event {
                UnitEvent::VehicleUpgraded {
                    player,
                    vehicle,
                    count,
                } if (*player, *vehicle) == (who, what) => u16::from(*count),
                _ => 0,
            })
            .sum()
    }

    /// The input for `step` and what it should come to; the model takes it in.
    pub(crate) fn step(&mut self, step: &Step) -> (Input, Result<(), TransitionError>) {
        match step {
            Step::NewMatch { lobby } => {
                let lobby = lobby.as_ref().map(|l| Lobby::parse(&l.write()).unwrap());
                *self = Self {
                    phase: Phase::Loading,
                    lobby: lobby.clone(),
                    accounts: std::mem::take(&mut self.accounts),
                    ..Self::default()
                };
                (Input::NewMatch(lobby), Ok(()))
            }
            Step::Accounts { accounts } => {
                self.accounts = accounts.iter().map(|a| a.toon()).collect();
                (Input::Accounts(self.accounts.clone()), Ok(()))
            }
            Step::Event { after, event } => {
                self.now = self.now.after(*after);
                let (at, event) = (self.now, event.decoded());
                let result = self.event(&event);
                (Input::Tracker { at, event }, result)
            }
            Step::Save {
                whose,
                totals,
                counters: saved,
            } => {
                let at = |step: &CounterStep| self.loop_of(step.who.id(), step.moment);
                let saved: Option<Vec<CounterScenario>> = match saved {
                    SavedCounters::Unread => None,
                    SavedCounters::Read(saved) => {
                        Some(saved.iter().map(|step| step.at(at(step))).collect())
                    }
                };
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
                        self.saved.insert(seat.player, seat.totals.score.expected());
                    }
                    if let Some(saved) = &saved {
                        self.counters.clone_from(saved);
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
                let save = rejoin_save(&seated);
                let save = match &saved {
                    Some(saved) => save.with_counters(counters(saved)),
                    None => save,
                };
                (Input::Save(save), result)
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
            // Units come before the first player is seated and after the match ended.
            Phase::Ended if matches!(event, TrackerEvent::Unit(_)) => return Ok(()),
            Phase::Loading if matches!(event, TrackerEvent::Unit(_)) => {}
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
                self.spawned.insert(*player, self.now);
            }
            TrackerEvent::TalentChosen { player, talent } => {
                self.view(*player)?.talents.push(talent.clone());
                self.picked.entry(*player).or_default().push(self.now);
            }
            TrackerEvent::LevelUp { player, level } => self.view(*player)?.level = *level,
            TrackerEvent::PlayerDeath { victim, killers } => {
                for id in std::iter::once(victim).chain(killers) {
                    self.view(*id)?;
                }
                let blow = self.blow(*victim).filter(|killer| killers.contains(killer));
                self.deaths.push((*victim, blow));
                self.view(*victim)?.deaths += 1;
                for killer in killers {
                    self.view(*killer)?.takedowns += 1;
                }
            }
            TrackerEvent::Unit(event) => self.units.push((self.now, *event)),
            TrackerEvent::MatchEnded => self.phase = Phase::Ended,
        }
        Ok(())
    }
}
