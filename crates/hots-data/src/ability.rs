//! A hero's ability as the game's tooltip shows it: its name, cost, cooldown and
//! description.

use crate::appended::Appended;
use crate::button::{self, ButtonText, TextError};
use crate::cooldown;
use crate::cost;
use crate::data::GameData;
use crate::hero::Hero;
use crate::layout::Key;
use crate::listed::ListedAbility;
use crate::markup::Markup;
use crate::palette::Palette;
use crate::strings::GameStrings;
use crate::tooltip::{Context, Rendered, Scaling, render};
use crate::vehicle::Vehicle;

/// An ability as its tooltip shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct Ability {
    /// Its button's id, which names it in the extension.
    pub id: String,
    /// Its key, if the game binds it to one.
    pub key: Option<Key>,
    /// Whether it cannot be pressed: its tooltip shows no key.
    pub passive: bool,
    /// Its name.
    pub name: String,
    /// What it costs (`Mana: 45`), if the tooltip shows a cost.
    pub cost: Option<Rendered>,
    /// Its cooldown (`Cooldown: 10 seconds`), if the tooltip shows one.
    pub cooldown: Option<Rendered>,
    /// Its description, drawn.
    pub text: Rendered,
    /// What its tooltip adds for the talents picked.
    pub appended: Vec<Appended>,
    /// The name of its icon's texture (`storm_ui_icon_seer_bolt`), if it has one.
    pub icon: Option<String>,
}

impl Ability {
    /// The tooltip of an ability `hero`'s hero-select screen lists.
    ///
    /// # Errors
    ///
    /// When its button, ability or their fields are missing, the string table lacks a
    /// string they name, or a string's markup is malformed. A number that cannot be
    /// computed is no error: it is among the failures of the line it is in.
    pub fn read(
        data: &GameData,
        strings: &GameStrings,
        palette: &Palette,
        hero: &Hero,
        listed: &ListedAbility,
    ) -> Result<Self, TextError> {
        let context = Context {
            data,
            palette,
            scaling: Scaling::Levels(hero.scaling()),
        };
        let button = listed.card_button.as_deref().unwrap_or(&listed.button);
        Ok(Self {
            appended: Appended::of_button(data, hero, button)?,
            ..Self::draw(&context, strings, listed)?
        })
    }

    /// The tooltip of an ability on the command card of `vehicle`.
    ///
    /// # Errors
    ///
    /// As [`Ability::read`].
    pub fn of_vehicle(
        data: &GameData,
        strings: &GameStrings,
        palette: &Palette,
        vehicle: &Vehicle,
        listed: &ListedAbility,
    ) -> Result<Self, TextError> {
        let context = Context {
            data,
            palette,
            scaling: Scaling::Upgrades(vehicle.upgrade()),
        };
        Self::draw(&context, strings, listed)
    }

    /// The tooltip, without what it adds for the talents picked.
    fn draw(
        context: &Context<'_>,
        strings: &GameStrings,
        listed: &ListedAbility,
    ) -> Result<Self, TextError> {
        let data = context.data;
        let ButtonText { name, tooltip } = ButtonText::read(data, strings, &listed.button)?;
        let draw = |line: Option<String>| {
            line.map(|line| {
                line.parse::<Markup>()
                    .map(|markup| render(&markup, context))
            })
            .transpose()
        };
        let abil = listed.abil.as_deref();
        Ok(Self {
            id: listed.button.clone(),
            key: listed.key,
            passive: listed.passive,
            name,
            cost: draw(cost::line(data, strings, abil, &listed.button)?)?,
            cooldown: draw(cooldown::line(data, strings, abil, &listed.button)?)?,
            text: render(&tooltip, context),
            appended: Vec::new(),
            icon: button::icon(data, &listed.button)?,
        })
    }
}
