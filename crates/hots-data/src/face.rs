//! A button's texts, drawn for a hero.

use crate::button::{ButtonText, TextError};
use crate::catalog::Catalog;
use crate::data::GameData;
use crate::hero::Hero;
use crate::markup::Markup;
use crate::palette::Palette;
use crate::path::FieldPath;
use crate::strings::GameStrings;
use crate::tooltip::{Context, Rendered, Scaling, render};

/// A button's texts, drawn.
#[derive(Debug, Clone, PartialEq)]
pub struct Face {
    /// Its name.
    pub name: String,
    /// The short text the game shows where there is no room for the tooltip
    /// (`SimpleDisplayText`); `None` when the button has none.
    pub short: Option<Rendered>,
    /// Its tooltip.
    pub text: Rendered,
}

impl Face {
    /// The strings the button's `Name`, `SimpleDisplayText` and `Tooltip` name, their
    /// numbers those of `hero`.
    pub(crate) fn read(
        data: &GameData,
        strings: &GameStrings,
        palette: &Palette,
        hero: &Hero,
        button: &str,
    ) -> Result<Self, TextError> {
        let short_key = data.text(
            Catalog::Button,
            button,
            &FieldPath::named("SimpleDisplayText"),
        )?;
        let ButtonText { name, tooltip } = ButtonText::read(data, strings, button)?;
        let context = Context {
            data,
            palette,
            scaling: Scaling::Levels(hero.scaling()),
        };
        let short = short_key
            .and_then(|key| strings.get(&key))
            .map(str::parse::<Markup>)
            .transpose()?
            .map(|markup| render(&markup, &context));
        Ok(Self {
            name,
            short,
            text: render(&tooltip, &context),
        })
    }
}
