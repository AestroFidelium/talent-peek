//! A quest a hero has from the start, as the quest column of the game's scoreboard lists
//! it: Zul'jin's You Want Axe?, whose tokens his Berserker's text only mentions.

use crate::button::{self, TextError};
use crate::counting::Counting;
use crate::data::GameData;
use crate::face::Face;
use crate::hero::{BaseQuest, Hero};
use crate::palette::Palette;
use crate::strings::GameStrings;
use crate::tooltip::Rendered;

/// A quest a hero has from the start.
#[derive(Debug, Clone, PartialEq)]
pub struct Quest {
    /// Its button's id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// What it asks for and gives, drawn: its button's short text, for the tooltip counts
    /// the running match's stacks, which the data does not know. A button without a short
    /// text shows its tooltip.
    pub text: Rendered,
    /// The name of its icon's texture, if it has one.
    pub icon: Option<String>,
    /// How it counts, if a token counter counts it.
    pub counting: Option<Counting>,
}

impl Quest {
    /// The quest `base` of `hero`, one of [`Hero::quests`].
    ///
    /// # Errors
    ///
    /// When the button or its fields are missing, the string table lacks a string they
    /// name, or a string's markup is malformed.
    pub fn read(
        data: &GameData,
        strings: &GameStrings,
        palette: &Palette,
        hero: &Hero,
        base: &BaseQuest,
    ) -> Result<Self, TextError> {
        let button = &base.button;
        let Face { name, short, text } = Face::read(data, strings, palette, hero, button)?;
        // What a tooltip counts with is not always in the short text.
        let counting = Counting::of_hero(data, hero, &base.behavior, &text)?;
        Ok(Self {
            id: button.clone(),
            name,
            text: short.unwrap_or(text),
            icon: button::icon(data, button)?,
            counting,
        })
    }
}
