//! An ability as a screen of the game lists it, its texts still to be read.

use crate::layout::Key;

/// An ability a hero's hero-select screen or a vehicle's command card lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedAbility {
    /// Its button (`CButton`): name, description and icon.
    pub button: String,
    /// The ability (`CAbil…`) it uses, whose cost and cooldown it shows; a passive trait
    /// has none.
    pub abil: Option<String>,
    /// Its key: where the command card puts its button or ability, else what a hero's
    /// flags make it (heroic, trait, mount); `None` for one the game binds to no key.
    pub key: Option<Key>,
    /// Whether it cannot be pressed: the command card shows it as passive or, off the
    /// card, it uses no ability.
    pub passive: bool,
    /// The button the command card shows for it, when that is another in the data: the
    /// hero-select screen has its own for some (`TracerBlinkHeroSelect`).
    pub(crate) card_button: Option<String>,
}
