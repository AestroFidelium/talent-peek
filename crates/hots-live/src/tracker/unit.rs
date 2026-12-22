//! The tracker events about units: heroes' blows and the maps' vehicles.

use crate::format::versioned::Value;
use crate::player::PlayerId;

use super::event::EventError;

/// `SUnitBornEvent`: `{0: index, 1: recycle, 2: type, 3: control player, …}`.
pub(super) const BORN: i64 = 1;
/// `SUnitDiedEvent`: `{0: index, 1: recycle, 2: killer, …}`.
pub(super) const DIED: i64 = 2;
/// `SUnitOwnerChangeEvent`: `{0: index, 1: recycle, 2: control player, …}`.
pub(super) const OWNER_CHANGE: i64 = 3;
/// `SUpgradeEvent`: `{0: player, 1: name, 2: count}`.
pub(super) const UPGRADE: i64 = 5;

/// A unit of the running match. The engine uses an index again once its unit is gone,
/// and counts how often in `recycle`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UnitTag {
    index: u32,
    recycle: u32,
}

impl UnitTag {
    /// The unit at `index`, the `recycle`-th there.
    #[must_use]
    pub fn new(index: u32, recycle: u32) -> Self {
        Self { index, recycle }
    }
}

/// A vehicle of a map's objective, which a player steers in place of their hero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Vehicle {
    /// The Dragon Knight of Dragon Shire.
    DragonKnight,
    /// The front seat of Volskaya Foundry's Triglav Protector.
    TriglavPilot,
    /// Its back seat.
    TriglavGunner,
}

impl Vehicle {
    const ALL: [Self; 3] = [Self::DragonKnight, Self::TriglavPilot, Self::TriglavGunner];

    /// Its unit's type, as the game names it.
    #[must_use]
    pub fn unit(self) -> &'static str {
        match self {
            Self::DragonKnight => "VehicleDragon",
            Self::TriglavPilot => "VolskayaVehicle",
            Self::TriglavGunner => "VolskayaVehicleGunner",
        }
    }

    fn of_unit(kind: &[u8]) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|vehicle| vehicle.unit().as_bytes() == kind)
    }

    /// The vehicle an upgrade is for: the unit's type and `Upgrade`.
    fn of_upgrade(name: &[u8]) -> Option<Self> {
        name.strip_suffix(b"Upgrade").and_then(Self::of_unit)
    }
}

/// What happens to a unit this crate follows, or may follow: the others die and change
/// hands in the same events.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnitEvent {
    /// A player's hero unit appears. A dead hero comes back as the same unit; some
    /// heroes have more than one (D.Va's mech and pilot).
    HeroBorn {
        /// The unit.
        unit: UnitTag,
        /// Whose it is.
        player: PlayerId,
    },
    /// A vehicle appears, with nobody in it.
    VehicleBorn {
        /// The unit.
        unit: UnitTag,
        /// Which vehicle it is.
        vehicle: Vehicle,
    },
    /// A unit passes to another player; a vehicle, to the player who gets in.
    OwnerChanged {
        /// The unit.
        unit: UnitTag,
        /// The new owner; `None` when it is the map.
        owner: Option<PlayerId>,
    },
    /// A unit dies.
    Died {
        /// The unit.
        unit: UnitTag,
        /// Whose blow it was; `None` when it was no player's. A team's minions and
        /// buildings strike for the team's computer player.
        killer: Option<PlayerId>,
    },
    /// The map makes a player's vehicles stronger.
    VehicleUpgraded {
        /// Whose vehicles.
        player: PlayerId,
        /// Which ones.
        vehicle: Vehicle,
        /// By how many upgrades, on top of those before.
        count: u8,
    },
}

impl UnitEvent {
    /// The event with the id `id`, or `None` when its unit or upgrade is not followed.
    pub(super) fn decode(id: i64, event: &Value) -> Result<Option<Self>, EventError> {
        match id {
            BORN => born(&Fields::new("UnitBorn", event)),
            DIED => died(&Fields::new("UnitDied", event)).map(Some),
            OWNER_CHANGE => owner_changed(&Fields::new("UnitOwnerChange", event)).map(Some),
            UPGRADE => upgraded(&Fields::new("Upgrade", event)),
            _ => Ok(None),
        }
    }
}

fn born(event: &Fields<'_>) -> Result<Option<UnitEvent>, EventError> {
    let kind = event.name(2, "type")?;
    if let Some(vehicle) = Vehicle::of_unit(kind) {
        let unit = event.tag()?;
        return Ok(Some(UnitEvent::VehicleBorn { unit, vehicle }));
    }
    if !kind.starts_with(b"Hero") {
        return Ok(None);
    }
    let unit = event.tag()?;
    let owner = event.owner(3)?;
    Ok(owner.map(|player| UnitEvent::HeroBorn { unit, player }))
}

fn died(event: &Fields<'_>) -> Result<UnitEvent, EventError> {
    Ok(UnitEvent::Died {
        unit: event.tag()?,
        killer: event
            .event
            .field(2)
            .and_then(Value::as_int)
            .and_then(|killer| PlayerId::try_from(killer).ok()),
    })
}

fn owner_changed(event: &Fields<'_>) -> Result<UnitEvent, EventError> {
    Ok(UnitEvent::OwnerChanged {
        unit: event.tag()?,
        owner: event.owner(2)?,
    })
}

fn upgraded(event: &Fields<'_>) -> Result<Option<UnitEvent>, EventError> {
    let Some(vehicle) = Vehicle::of_upgrade(event.name(1, "name")?) else {
        return Ok(None);
    };
    let player = event.int(0, "player")?;
    let count = event.int(2, "count")?;
    Ok(Some(UnitEvent::VehicleUpgraded {
        player: PlayerId::try_from(player).map_err(|_| event.invalid("player", player))?,
        vehicle,
        count: u8::try_from(count).map_err(|_| event.invalid("count", count))?,
    }))
}

/// An event's fields, by their numbers.
struct Fields<'a> {
    name: &'static str,
    event: &'a Value,
}

impl<'a> Fields<'a> {
    fn new(name: &'static str, event: &'a Value) -> Self {
        Self { name, event }
    }

    fn missing(&self, key: &'static str) -> EventError {
        EventError::Missing {
            event: self.name,
            key,
        }
    }

    fn invalid(&self, key: &'static str, value: i64) -> EventError {
        EventError::Invalid {
            event: self.name,
            key,
            value,
        }
    }

    fn name(&self, field: i64, key: &'static str) -> Result<&'a [u8], EventError> {
        self.event
            .field(field)
            .and_then(Value::as_blob)
            .ok_or_else(|| self.missing(key))
    }

    fn int(&self, field: i64, key: &'static str) -> Result<i64, EventError> {
        self.event
            .field(field)
            .and_then(Value::as_int)
            .ok_or_else(|| self.missing(key))
    }

    fn count(&self, field: i64, key: &'static str) -> Result<u32, EventError> {
        let value = self.int(field, key)?;
        u32::try_from(value).map_err(|_| self.invalid(key, value))
    }

    fn tag(&self) -> Result<UnitTag, EventError> {
        Ok(UnitTag::new(
            self.count(0, "index")?,
            self.count(1, "recycle")?,
        ))
    }

    /// The player who owns the unit; `None` for the map, player 0.
    fn owner(&self, field: i64) -> Result<Option<PlayerId>, EventError> {
        let owner = self.int(field, "owner")?;
        Ok(PlayerId::try_from(owner).ok())
    }
}
