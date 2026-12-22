//! A hero: its talent tree, the abilities its hero-select screen lists, and how its
//! numbers grow with its level.

use std::collections::{BTreeMap, HashMap};

use crate::catalog::Catalog;
use crate::data::{GameData, LookupError};
use crate::formula::DataRef;
use crate::layout::{Key, Layout};
use crate::node::Node;
use crate::path::FieldPath;

/// What a tooltip needs of a hero.
#[derive(Debug, Clone)]
pub struct Hero {
    tree: Box<[Tier]>,
    abilities: Box<[HeroAbility]>,
    scaling: LevelScaling,
    /// The units the hero is played as (`Unit`, `AlternateUnitArray`).
    units: Box<[String]>,
}

/// An ability the hero-select screen lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeroAbility {
    /// Its button (`CButton`): name, description and icon.
    pub button: String,
    /// The ability (`CAbil…`) it uses, whose cost and cooldown it shows; a passive trait
    /// has none.
    pub abil: Option<String>,
    /// Its key: where the hero's command card puts its button or ability, else what its
    /// flags make it (heroic, trait, mount); `None` for one the game binds to no key.
    pub key: Option<Key>,
    /// Whether it cannot be pressed: the command card shows it as passive or, off the
    /// card, it uses no ability.
    pub passive: bool,
    /// The button the command card shows for it, when that is another in the data: the
    /// hero-select screen has its own for some (`TracerBlinkHeroSelect`).
    pub(crate) card_button: Option<String>,
}

/// A tier of a talent tree: the talents a hero picks one of at a level.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tier {
    /// The level it opens at (`TalentTierArray[…].Level`).
    pub level: u8,
    /// Whether its talents are the heroic abilities (`ContainsHeroic`).
    pub heroic: bool,
    /// Its talents, by their columns.
    pub talents: Box<[TreeTalent]>,
}

/// A talent in its tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeTalent {
    /// The `CTalent` id.
    pub id: String,
    /// The talents one of which must have been picked before it can be
    /// (`PrerequisiteTalentArray`): a heroic's upgrade requires the heroic.
    pub requires: Box<[String]>,
}

/// The fields of a hero's data that grow with its level, by the fraction per level; their
/// paths [without zeros](FieldPath::without_zeros).
#[derive(Debug, Clone, Default)]
pub struct LevelScaling(HashMap<DataRef, f64>);

impl Hero {
    /// The hero with this `CHero` id.
    ///
    /// # Errors
    ///
    /// When there is no such hero, or a tier's level is not a number.
    pub fn read(data: &GameData, id: &str) -> Result<Self, LookupError> {
        let definitions = data.definitions(Catalog::Hero, id)?;
        let tree = tree(data, id, definitions)?;
        let unit = data.text(Catalog::Hero, id, &FieldPath::named("Unit"))?;
        let layout = unit
            .as_deref()
            .and_then(|unit| data.definitions(Catalog::Unit, unit).ok())
            .map(Layout::of_unit)
            .unwrap_or_default();
        let alternates = definitions
            .iter()
            .flat_map(|definition| definition.children_named("AlternateUnitArray"))
            .filter_map(|unit| unit.attribute("value"))
            .map(str::to_owned);
        let units = unit.into_iter().chain(alternates).collect();
        // So are its abilities.
        let abilities = latest_list(definitions, "HeroAbilArray", |entry| {
            if !flag(entry, "ShowInHeroSelect") {
                return None;
            }
            let button = entry.attribute("Button").filter(|id| !id.is_empty())?;
            let abil = entry.attribute("Abil").filter(|id| !id.is_empty());
            let placed = layout.placed(button, abil);
            Some(HeroAbility {
                button: button.to_owned(),
                abil: abil.map(str::to_owned),
                key: placed
                    .map(|placed| placed.key)
                    .or_else(|| flagged_key(entry)),
                passive: placed.map_or(abil.is_none(), |placed| placed.passive),
                card_button: placed
                    .and_then(|placed| placed.face.as_deref())
                    .filter(|&face| {
                        face != button && data.definitions(Catalog::Button, face).is_ok()
                    })
                    .map(str::to_owned),
            })
        });
        Ok(Self {
            tree,
            abilities,
            scaling: LevelScaling::of_definitions(definitions),
            units,
        })
    }

    /// Its talent tree, tier by tier.
    #[must_use]
    pub fn tree(&self) -> &[Tier] {
        &self.tree
    }

    /// The `CTalent` ids of its tree, tier by tier.
    pub fn talents(&self) -> impl Iterator<Item = &str> {
        self.tree
            .iter()
            .flat_map(|tier| &tier.talents)
            .map(|talent| talent.id.as_str())
    }

    /// The ability its hero-select screen lists that uses `abil`.
    #[must_use]
    pub fn ability_of(&self, abil: &str) -> Option<&HeroAbility> {
        self.abilities
            .iter()
            .find(|ability| ability.abil.as_deref() == Some(abil))
    }

    /// The abilities its hero-select screen lists, in the order the data lists them.
    #[must_use]
    pub fn abilities(&self) -> &[HeroAbility] {
        &self.abilities
    }

    /// The quests it has from the start, by their buttons (`Face`), each once: the
    /// behaviors of its units that the data marks as quests
    /// (`BehaviorCategories[Quest]`). They are what the game's scoreboard lists.
    ///
    /// # Errors
    ///
    /// When the parents of a behavior are missing or go round in a circle.
    pub fn quests(&self, data: &GameData) -> Result<Vec<String>, LookupError> {
        let is_quest = FieldPath::of(&[("BehaviorCategories", Some("Quest"))]);
        let face = FieldPath::named("Face");
        let mut quests = Vec::new();
        for behavior in self
            .units
            .iter()
            .filter_map(|unit| data.definitions(Catalog::Unit, unit).ok())
            .flatten()
            .flat_map(|definition| definition.children_named("BehaviorArray"))
            .filter_map(|behavior| behavior.attribute("Link"))
            // A unit may link a behavior the data does not have.
            .filter(|behavior| data.definitions(Catalog::Behavior, behavior).is_ok())
        {
            let field = |path| data.text(Catalog::Behavior, behavior, path);
            if field(&is_quest)?.as_deref() != Some("1") {
                continue;
            }
            if let Some(button) = field(&face)?
                && !quests.contains(&button)
            {
                quests.push(button);
            }
        }
        Ok(quests)
    }

    /// How its numbers grow.
    #[must_use]
    pub fn scaling(&self) -> &LevelScaling {
        &self.scaling
    }
}

/// The talent tree, listed whole by the latest definition that has one: its entries
/// grouped by `Tier` and ordered by `Column`. An entry without a tier is in none.
fn tree(data: &GameData, id: &str, definitions: &[Node]) -> Result<Box<[Tier]>, LookupError> {
    let mut tiers: BTreeMap<u8, Vec<(u8, TreeTalent)>> = BTreeMap::new();
    for (tier, column, talent) in latest_list(definitions, "TalentTreeArray", |entry| {
        let tier = entry.attribute("Tier")?.parse::<u8>().ok()?;
        let column = entry
            .attribute("Column")
            .and_then(|column| column.parse().ok())
            .unwrap_or(0);
        let talent = TreeTalent {
            id: entry.attribute("Talent")?.to_owned(),
            requires: entry
                .children_named("PrerequisiteTalentArray")
                .filter_map(|required| required.attribute("value"))
                .map(str::to_owned)
                .collect(),
        };
        Some((tier, column, talent))
    }) {
        tiers.entry(tier).or_default().push((column, talent));
    }
    tiers
        .into_iter()
        .map(|(tier, mut talents)| {
            talents.sort_by_key(|&(column, _)| column);
            // The tiers' array is the class default's, which a hero overrides by index:
            // tier n sits at n - 1.
            let index = tier.saturating_sub(1).to_string();
            let field = |name| {
                data.text(
                    Catalog::Hero,
                    id,
                    &FieldPath::of(&[("TalentTierArray", Some(&index)), (name, None)]),
                )
            };
            let level = match field("Level")? {
                Some(level) => level
                    .trim()
                    .parse()
                    .map_err(|_| LookupError::NotANumber(level.into()))?,
                None => 0,
            };
            Ok(Tier {
                level,
                heroic: field("ContainsHeroic")?.as_deref() == Some("1"),
                talents: talents.into_iter().map(|(_, talent)| talent).collect(),
            })
        })
        .collect()
}

/// What the latest definition that lists any `name` children makes of them.
fn latest_list<T>(definitions: &[Node], name: &str, item: impl Fn(&Node) -> Option<T>) -> Box<[T]> {
    definitions
        .iter()
        .rev()
        .find(|definition| definition.children_named(name).next().is_some())
        .map(|definition| definition.children_named(name).filter_map(&item).collect())
        .unwrap_or_default()
}

/// Whether a hero's ability has a flag on (`<Flags index="Heroic" value="1"/>`).
fn flag(entry: &Node, name: &str) -> bool {
    entry
        .children_named("Flags")
        .any(|flag| flag.attribute("index") == Some(name) && flag.attribute("value") == Some("1"))
}

/// The key an ability's flags give it, for one off the command card.
fn flagged_key(entry: &Node) -> Option<Key> {
    [
        ("Heroic", Key::R),
        ("Trait", Key::D),
        ("MountReplacement", Key::Z),
    ]
    .into_iter()
    .find_map(|(name, key)| flag(entry, name).then_some(key))
}

impl LevelScaling {
    /// The level scaling of the hero with this `CHero` id: its `LevelScalingArray`.
    ///
    /// # Errors
    ///
    /// When there is no such hero.
    pub fn of_hero(data: &GameData, id: &str) -> Result<Self, LookupError> {
        data.definitions(Catalog::Hero, id)
            .map(Self::of_definitions)
    }

    /// The fraction `field` grows by per level (`0.04`), if it grows.
    #[must_use]
    pub fn per_level(&self, field: &DataRef) -> Option<f64> {
        let field = DataRef::new(field.catalog(), field.entry(), field.path().without_zeros());
        self.0.get(&field).copied()
    }

    /// Every modification that names a catalog, entry, field and value the way the data
    /// does; one that does not is no scaling.
    fn of_definitions(definitions: &[Node]) -> Self {
        Self(
            definitions
                .iter()
                .flat_map(|definition| definition.children_named("LevelScalingArray"))
                .flat_map(|array| array.children_named("Modifications"))
                .filter_map(|modification| {
                    let catalog = child_value(modification, "Catalog")?.parse().ok()?;
                    let entry = child_value(modification, "Entry")?;
                    let path: FieldPath = child_value(modification, "Field")?.parse().ok()?;
                    let fraction = child_value(modification, "Value")?.trim().parse().ok()?;
                    Some((DataRef::new(catalog, entry, path.without_zeros()), fraction))
                })
                .collect(),
        )
    }
}

/// The `value` of `node`'s first child called `name`.
fn child_value<'a>(node: &'a Node, name: &str) -> Option<&'a str> {
    node.children_named(name)
        .next()
        .and_then(|child| child.attribute("value"))
}
