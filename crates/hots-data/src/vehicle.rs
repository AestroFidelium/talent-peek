//! The vehicles of the maps' objectives, which a player steers in place of their hero.

use crate::catalog::Catalog;
use crate::data::{GameData, LookupError};
use crate::layout::{Key, Layout};
use crate::listed::ListedAbility;
use crate::upgrade::Upgrade;

/// A map with vehicles.
#[derive(Debug, Clone, Copy)]
pub struct Map {
    /// The folder of its mod's name, without `.stormmod`.
    pub folder: &'static str,
    /// Its vehicles' units, one for each seat.
    pub vehicles: &'static [&'static str],
}

/// The maps with vehicles: Dragon Shire's Dragon Knight, and the pilot's and gunner's
/// seats of Volskaya Foundry's Triglav Protector.
pub const MAPS: [Map; 2] = [
    Map {
        folder: "dragonshire",
        vehicles: &["VehicleDragon"],
    },
    Map {
        folder: "volskayadata",
        vehicles: &["VolskayaVehicle", "VolskayaVehicleGunner"],
    },
];

/// The keys of a command card, in the order the game shows them.
const KEYS: [Key; 6] = [Key::Q, Key::W, Key::E, Key::R, Key::D, Key::Z];

/// What the tooltips of a vehicle's abilities need of it.
#[derive(Debug, Clone)]
pub struct Vehicle {
    abilities: Box<[ListedAbility]>,
    upgrade: Upgrade,
}

impl Vehicle {
    /// The vehicle with this `CUnit` id.
    ///
    /// # Errors
    ///
    /// When there is no such unit.
    pub fn read(data: &GameData, unit: &str) -> Result<Self, LookupError> {
        let definitions = data.definitions(Catalog::Unit, unit)?;
        // The Triglav Protector's card has a button for a flight the game no longer has.
        let known = |abil: &str| data.definitions(Catalog::Abil, abil).is_ok();
        let card = Layout::of_unit(definitions);
        let abilities = KEYS
            .into_iter()
            .filter_map(|key| {
                // Of a key's buttons the last is the one there as it is: those before it
                // (stop roaring) take its place while their ability can be used.
                card.on(key)
                    .filter(|placed| placed.passive || placed.abil.as_deref().is_some_and(known))
                    .filter_map(|placed| {
                        Some(ListedAbility {
                            button: placed.face.as_deref()?.to_owned(),
                            abil: placed.abil.as_deref().map(str::to_owned),
                            key: Some(key),
                            passive: placed.passive,
                            card_button: None,
                        })
                    })
                    .last()
            })
            .collect();
        Ok(Self {
            abilities,
            upgrade: Upgrade::read(data, &format!("{unit}Upgrade")),
        })
    }

    /// The abilities on its command card, by their keys.
    #[must_use]
    pub fn abilities(&self) -> &[ListedAbility] {
        &self.abilities
    }

    /// The upgrade the map gives it.
    #[must_use]
    pub fn upgrade(&self) -> &Upgrade {
        &self.upgrade
    }
}
