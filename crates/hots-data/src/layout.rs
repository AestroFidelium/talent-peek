//! A unit's command card: the key each of its buttons sits on.

use crate::node::Node;

/// The key an ability sits on, as the game binds it by default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    /// The first basic ability (`Ability1`).
    Q,
    /// The second basic ability.
    W,
    /// The third basic ability.
    E,
    /// A heroic ability.
    R,
    /// The trait.
    D,
    /// The mount, or what a hero has in its place.
    Z,
}

impl Key {
    /// The key of a command card slot (`Ability1` is Q); `None` for the slots of other
    /// commands (`Cancel`, `Hearth`).
    fn of_slot(slot: &str) -> Option<Self> {
        Some(match slot {
            "Ability1" => Self::Q,
            "Ability2" => Self::W,
            "Ability3" => Self::E,
            "Heroic" => Self::R,
            "Trait" => Self::D,
            "Mount" => Self::Z,
            _ => return None,
        })
    }

    /// The key's letter.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Q => "Q",
            Self::W => "W",
            Self::E => "E",
            Self::R => "R",
            Self::D => "D",
            Self::Z => "Z",
        }
    }
}

/// The buttons of a command card that sit on a key.
#[derive(Debug, Default)]
pub(crate) struct Layout(Vec<Placed>);

/// A button on a command card.
#[derive(Debug)]
pub(crate) struct Placed {
    pub(crate) key: Key,
    /// The button it shows (`CButton`).
    pub(crate) face: Option<Box<str>>,
    /// The ability its command uses (`AbilCmd="SeerBolt,Execute"`).
    pub(crate) abil: Option<Box<str>>,
    /// Whether it only shows what the hero has: pressing it does nothing.
    pub(crate) passive: bool,
}

impl Layout {
    /// The card a unit's definitions lay out, the latest definition first.
    pub(crate) fn of_unit(definitions: &[Node]) -> Self {
        Self(
            definitions
                .iter()
                .rev()
                .flat_map(|definition| definition.children_named("CardLayouts"))
                .flat_map(|card| card.children_named("LayoutButtons"))
                .filter_map(|button| {
                    Some(Placed {
                        key: Key::of_slot(button.attribute("Slot")?)?,
                        face: button.attribute("Face").map(Box::from),
                        abil: button
                            .attribute("AbilCmd")
                            .and_then(|command| command.split(',').next())
                            .map(Box::from),
                        passive: button.attribute("Type") == Some("Passive"),
                    })
                })
                .collect(),
        )
    }

    /// The buttons on `key`, in the order the card lists them.
    pub(crate) fn on(&self, key: Key) -> impl Iterator<Item = &Placed> {
        self.0.iter().filter(move |placed| placed.key == key)
    }

    /// The button `face`; for one only the hero-select screen has, the button of its
    /// ability `abil`.
    pub(crate) fn placed(&self, face: &str, abil: Option<&str>) -> Option<&Placed> {
        let by_face = self
            .0
            .iter()
            .find(|placed| placed.face.as_deref() == Some(face));
        let by_abil = || {
            let abil = abil?;
            self.0
                .iter()
                .find(|placed| placed.abil.as_deref() == Some(abil))
        };
        by_face.or_else(by_abil)
    }
}
