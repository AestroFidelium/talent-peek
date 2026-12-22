//! The hotkey frame at the right of a talent's row in the game's talent panel
//! (`HeroAbilHotkeyFrame`): the key of the ability the talent belongs to, or its kind,
//! with an upgrade arrow or a quest mark.
//!
//! The frame is drawn by the game's code, not its data; these rules are ours, fitted on
//! what the game shows (Orphea's first tier: `Q` with the arrow, `E` with the quest mark,
//! `Trait` with the arrow; Uther's tiers 1, 4, 7, 10 and 16, where Armor of Faith is
//! flagged `Trait` and names Holy Light: `Q`).

use crate::catalog::Catalog;
use crate::data::{GameData, LookupError};
use crate::hero::Hero;
use crate::layout::Key;
use crate::path::FieldPath;

/// What a talent's hotkey frame shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hotkey {
    /// Its text.
    pub label: Label,
    /// The icon before it, if any.
    pub mark: Option<Mark>,
}

/// The text of a hotkey frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Label {
    /// The key of the ability the talent belongs to; never `D`, which reads `Trait`.
    Key(Key),
    /// The talent is a heroic ability.
    Heroic,
    /// The talent belongs to the trait.
    Trait,
    /// The talent is an ability of its own, on no key (`Active`).
    Active,
    /// The talent belongs to no ability.
    Passive,
}

/// The icon before a hotkey frame's text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    /// The talent changes the ability (the arrow).
    Upgrade,
    /// The talent is a quest (`QuestData`).
    Quest,
}

impl Label {
    /// The text as the game's English strings write it (`UI/Heroic`, `UI/Trait`,
    /// `UI/Active`, `UI/Passive`).
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Key(key) => key.as_str(),
            Self::Heroic => "Heroic (R)",
            Self::Trait => "Trait",
            Self::Active => "Active",
            Self::Passive => "Passive",
        }
    }
}

impl Mark {
    /// The mark's name in the extension.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Upgrade => "upgrade",
            Self::Quest => "quest",
        }
    }
}

/// The fields of a `CTalent` its row depends on.
#[derive(Debug)]
pub(crate) struct TalentFields {
    /// The ability it belongs to, or is (`Abil`).
    pub(crate) abil: Option<String>,
    /// Whether it is an ability of its own (`Active`): a heroic, or a new active.
    pub(crate) active: bool,
    is_trait: bool,
    /// The behavior that counts the quest it is (`QuestData`).
    pub(crate) quest: Option<String>,
}

impl TalentFields {
    /// The fields of the `CTalent` `talent`.
    ///
    /// # Errors
    ///
    /// When there is no such talent.
    pub(crate) fn read(data: &GameData, talent: &str) -> Result<Self, LookupError> {
        let text = |path: &FieldPath| {
            data.text(Catalog::Talent, talent, path)
                .map(|value| value.filter(|value| !value.is_empty()))
        };
        let flag = |name| text(&FieldPath::named(name)).map(|value| value.as_deref() == Some("1"));
        Ok(Self {
            abil: text(&FieldPath::named("Abil"))?,
            active: flag("Active")?,
            is_trait: flag("Trait")?,
            quest: text(&FieldPath::of(&[
                ("QuestData", None),
                ("StackBehavior", None),
            ]))?,
        })
    }
}

impl Hotkey {
    /// The hotkey frame of a talent of `hero`'s tree. Its `Abil` names the ability it
    /// belongs to, keyed as `hero`'s hero-select screen keys it; without a key `Trait` puts
    /// it on the trait; `Active` makes it an ability of its own (a heroic is one: no arrow);
    /// `QuestData` makes it a quest.
    pub(crate) fn of_talent(talent: &TalentFields, hero: &Hero) -> Self {
        let key = talent
            .abil
            .as_deref()
            .and_then(|abil| hero.ability_of(abil).and_then(|ability| ability.key));
        let label = match key {
            Some(Key::R) if talent.active => Label::Heroic,
            Some(key) if key != Key::D => Label::Key(key),
            Some(_) => Label::Trait,
            None if talent.is_trait => Label::Trait,
            None if talent.active => Label::Active,
            None => Label::Passive,
        };
        let mark = if talent.quest.is_some() {
            Some(Mark::Quest)
        } else if !talent.active && (talent.is_trait || key.is_some()) {
            Some(Mark::Upgrade)
        } else {
            None
        };
        Self { label, mark }
    }
}
