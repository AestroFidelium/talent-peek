//! The units of the match that tell of its players: whose blow killed a hero, and who
//! sits in a vehicle.

use std::collections::BTreeMap;

use crate::player::PlayerId;
use crate::snapshot::Ride;
use crate::tracker::{GameLoop, UnitEvent, UnitTag, Vehicle};

/// How long before its player's death a hero's unit dies, at most: mostly one game
/// loop, at times none.
const BLOW_LEAD: u32 = 1;

/// The heroes' and vehicles' units.
#[derive(Debug, Clone, Default)]
pub(super) struct Units {
    /// Heroes' units stay when they die: the hero comes back as the same one.
    followed: BTreeMap<UnitTag, Unit>,
    /// The last blow that killed a hero unit of each player.
    blows: BTreeMap<PlayerId, Blow>,
    /// The vehicle each player steers.
    driven: BTreeMap<PlayerId, UnitTag>,
    /// How many upgrades the map gave each player's vehicles.
    levels: BTreeMap<(PlayerId, Vehicle), u16>,
}

#[derive(Debug, Clone, Copy)]
enum Unit {
    Hero(PlayerId),
    Vehicle(Vehicle),
}

#[derive(Debug, Clone, Copy)]
struct Blow {
    at: GameLoop,
    killer: Option<PlayerId>,
}

impl Units {
    pub(super) fn on(&mut self, at: GameLoop, event: UnitEvent) {
        match event {
            UnitEvent::HeroBorn { unit, player } => self.appear(unit, Unit::Hero(player)),
            UnitEvent::VehicleBorn { unit, vehicle } => self.appear(unit, Unit::Vehicle(vehicle)),
            UnitEvent::OwnerChanged { unit, owner } => {
                if let Some(Unit::Vehicle(_)) = self.followed.get(&unit) {
                    self.vacate(unit);
                    if let Some(driver) = owner {
                        self.driven.insert(driver, unit);
                    }
                }
            }
            UnitEvent::Died { unit, killer } => match self.followed.get(&unit) {
                Some(&Unit::Hero(player)) => {
                    self.blows.insert(player, Blow { at, killer });
                }
                Some(Unit::Vehicle(_)) => {
                    self.followed.remove(&unit);
                    self.vacate(unit);
                }
                None => {}
            },
            UnitEvent::VehicleUpgraded {
                player,
                vehicle,
                count,
            } => {
                let level = self.levels.entry((player, vehicle)).or_default();
                *level = level.saturating_add(u16::from(count));
            }
        }
    }

    fn appear(&mut self, tag: UnitTag, unit: Unit) {
        self.followed.insert(tag, unit);
        self.vacate(tag);
    }

    /// Whoever sits in the vehicle `tag` gets out.
    fn vacate(&mut self, tag: UnitTag) {
        self.driven.retain(|_, driven| *driven != tag);
    }

    /// Whose blow killed the hero of `victim`, who the stream says died at `at`.
    pub(super) fn killer(&self, victim: PlayerId, at: GameLoop) -> Option<PlayerId> {
        let blow = self.blows.get(&victim)?;
        blow.killer.filter(|_| at <= blow.at.after(BLOW_LEAD))
    }

    /// The vehicle `player` steers.
    pub(super) fn ride(&self, player: PlayerId) -> Option<Ride> {
        let Unit::Vehicle(vehicle) = *self.followed.get(self.driven.get(&player)?)? else {
            return None;
        };
        let level = self.levels.get(&(player, vehicle)).copied();
        Some(Ride {
            vehicle,
            level: level.unwrap_or_default(),
        })
    }
}
