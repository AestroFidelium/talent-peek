//! The catalogs a tooltip's formulas read: each holds the entries of one kind.

use std::fmt;
use std::str::FromStr;

/// A data catalog, as a formula names it (`Effect,OrpheaDreadLineDamage,Amount`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Catalog {
    /// Abilities (`CAbil…`).
    Abil,
    /// Accumulators (`CAccumulator…`).
    Accumulator,
    /// Actors (`CActor…`).
    Actor,
    /// Behaviors (`CBehavior…`).
    Behavior,
    /// Buttons (`CButton`): an icon and the names of its strings.
    Button,
    /// Effects (`CEffect…`).
    Effect,
    /// Heroes (`CHero`): their talents and level scaling.
    Hero,
    /// Talents (`CTalent`).
    Talent,
    /// Units (`CUnit`).
    Unit,
    /// Upgrades (`CUpgrade`): what a match makes stronger as it goes on.
    Upgrade,
    /// Validators (`CValidator…`).
    Validator,
    /// Weapons (`CWeapon…`).
    Weapon,
}

/// Why a string is not a [`Catalog`]'s name.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0:?} is not a catalog a formula reads")]
pub struct CatalogError(Box<str>);

impl Catalog {
    /// Every catalog.
    pub const ALL: [Self; 12] = [
        Self::Abil,
        Self::Accumulator,
        Self::Actor,
        Self::Behavior,
        Self::Button,
        Self::Effect,
        Self::Hero,
        Self::Talent,
        Self::Unit,
        Self::Upgrade,
        Self::Validator,
        Self::Weapon,
    ];

    /// The name formulas use.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Abil => "Abil",
            Self::Accumulator => "Accumulator",
            Self::Actor => "Actor",
            Self::Behavior => "Behavior",
            Self::Button => "Button",
            Self::Effect => "Effect",
            Self::Hero => "Hero",
            Self::Talent => "Talent",
            Self::Unit => "Unit",
            Self::Upgrade => "Upgrade",
            Self::Validator => "Validator",
            Self::Weapon => "Weapon",
        }
    }

    /// The catalog an entry belongs to, by its element's class: `CEffectDamage` is an
    /// effect. Abilities, effects and the like come in subclasses; buttons, heroes, talents,
    /// units and upgrades have one class each, and `CHeroRole` or `CTalentProfile` are other catalogs.
    ///
    /// ```
    /// use hots_data::catalog::Catalog;
    /// assert_eq!(Catalog::of_class("CBehaviorBuff"), Some(Catalog::Behavior));
    /// assert_eq!(Catalog::of_class("CHeroRole"), None);
    /// ```
    #[must_use]
    pub fn of_class(class: &str) -> Option<Self> {
        let name = class.strip_prefix('C')?;
        Self::ALL.into_iter().find(|catalog| {
            let Some(rest) = name.strip_prefix(catalog.name()) else {
                return false;
            };
            rest.is_empty()
                || (catalog.has_subclasses() && rest.starts_with(|c: char| c.is_ascii_uppercase()))
        })
    }

    fn has_subclasses(self) -> bool {
        !matches!(
            self,
            Self::Button | Self::Hero | Self::Talent | Self::Unit | Self::Upgrade
        )
    }
}

impl FromStr for Catalog {
    type Err = CatalogError;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|catalog| catalog.name() == name)
            .ok_or_else(|| CatalogError(name.into()))
    }
}

impl fmt::Display for Catalog {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}
