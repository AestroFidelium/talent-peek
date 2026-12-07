//! A talent as the game shows it: its row in the talent panel (name, short description,
//! hotkey frame) and its tooltip (name and description), as its button names them.

use crate::button::{ButtonText, TextError, field};
use crate::catalog::Catalog;
use crate::data::GameData;
use crate::hero::Hero;
use crate::hotkey::{Hotkey, TalentFields};
use crate::markup::Markup;
use crate::palette::Palette;
use crate::path::FieldPath;
use crate::strings::GameStrings;
use crate::tooltip::{Context, Rendered, render};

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
        let face = field(data, Catalog::Talent, talent, "Face")?;
        let short_key = data.text(
            Catalog::Button,
            &face,
            &FieldPath::named("SimpleDisplayText"),
        )?;
        let ButtonText { name, tooltip } = ButtonText::read(data, strings, &face)?;
        let context = Context {
            data,
            palette,
            scaling: hero.scaling(),
        };
        let short = short_key
            .and_then(|key| strings.get(&key))
            .map(|text| {
                text.parse::<Markup>()
                    .map(|markup| render(&markup, &context))
            })
            .transpose()?;
        let fields = TalentFields::read(data, talent)?;
        // An ability of its own that the hero-select screen lists: the talent is it.
        let ability = fields
            .abil
            .as_deref()
            .filter(|_| fields.active)
            .and_then(|abil| hero.ability_of(abil))
            .map(|ability| ability.button.clone());
        let hotkey = Hotkey::of_talent(&fields, hero);
        Ok(Self {
            name,
            short,
            hotkey,
            ability,
            text: render(&tooltip, &context),
        })
    }
}
