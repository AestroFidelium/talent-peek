//! A talent as the game shows it: its row in the talent panel (name, short description,
//! hotkey frame) and its tooltip (name and description), as its button names them.

use crate::button::{TextError, field};
use crate::catalog::Catalog;
use crate::counting::Counting;
use crate::data::GameData;
use crate::face::Face;
use crate::hero::Hero;
use crate::hotkey::{Hotkey, TalentFields};
use crate::palette::Palette;
use crate::strings::GameStrings;
use crate::tooltip::Rendered;

/// A talent as its row and its tooltip show it.
#[derive(Debug, Clone, PartialEq)]
pub struct TalentText {
    /// The talent's name.
    pub name: String,
    /// The one line its row shows under the name, drawn; `None` when its button has
    /// none (`SimpleDisplayText`).
    pub short: Option<Rendered>,
    /// The hotkey frame its row shows.
    pub hotkey: Hotkey,
    /// The button of the hero-select ability the talent is (a heroic: its row picks the
    /// ability), if it is one.
    pub ability: Option<String>,
    /// Its description, drawn.
    pub text: Rendered,
    /// How it counts, if it is a quest and a counter that comes with it, or with the hero,
    /// counts it.
    pub counting: Option<Counting>,
}

impl TalentText {
    /// The text of `talent`, a `CTalent` id of `hero`'s tree: its `Face` button's `Name`,
    /// `SimpleDisplayText` and `Tooltip` strings, and its hotkey frame.
    ///
    /// # Errors
    ///
    /// When the talent, its button or their fields are missing, the string table lacks
    /// the name or the description, or a string's markup is malformed. A number that
    /// cannot be computed is no error: it is among the text's failures.
    pub fn read(
        data: &GameData,
        strings: &GameStrings,
        palette: &Palette,
        hero: &Hero,
        talent: &str,
    ) -> Result<Self, TextError> {
        let button = field(data, Catalog::Talent, talent, "Face")?;
        let Face { name, short, text } = Face::read(data, strings, palette, hero, &button)?;
        let fields = TalentFields::read(data, talent)?;
        // An ability of its own that the hero-select screen lists: the talent is it.
        let ability = fields
            .abil
            .as_deref()
            .filter(|_| fields.active)
            .and_then(|abil| hero.ability_of(abil))
            .map(|ability| ability.button.clone());
        let hotkey = Hotkey::of_talent(&fields, hero);
        let counting = match &fields.quest {
            Some(counter) => Counting::of_talent(data, hero, talent, counter, &text)?,
            None => None,
        };
        Ok(Self {
            name,
            short,
            hotkey,
            ability,
            text,
            counting,
        })
    }
}
