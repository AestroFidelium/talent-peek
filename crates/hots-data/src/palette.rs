//! The colours tooltips name: constants and font styles from `FontStyles.StormStyle`.

use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;

/// How many constants a colour may go through before it counts as a cycle.
const MAX_INDIRECTION: usize = 8;

/// An opaque colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Color([u8; 3]);

/// Why a string is not a [`Color`]'s six hex digits.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0:?} is not a colour (six hex digits)")]
pub struct ColorError(Box<str>);

impl FromStr for Color {
    type Err = ColorError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let error = || ColorError(text.into());
        if text.len() != 6 || !text.is_ascii() {
            return Err(error());
        }
        let channel = |at: usize| {
            text.get(at..at + 2)
                .and_then(|hex| u8::from_str_radix(hex, 16).ok())
        };
        match (channel(0), channel(2), channel(4)) {
            (Some(red), Some(green), Some(blue)) if !text.starts_with('+') => {
                Ok(Self([red, green, blue]))
            }
            _ => Err(error()),
        }
    }
}

impl fmt::Display for Color {
    /// Six lower-case hex digits, as CSS takes them after `#`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [red, green, blue] = self.0;
        write!(f, "{red:02x}{green:02x}{blue:02x}")
    }
}

/// The game's colour constants and font styles.
#[derive(Debug, Clone, Default)]
pub struct Palette {
    constants: HashMap<Box<str>, Box<str>>,
    /// Each style's text colour, as written.
    styles: HashMap<Box<str>, Option<Box<str>>>,
}

impl Palette {
    /// Adds the constants and styles of a `.StormStyle` file, replacing those of the
    /// same name.
    ///
    /// # Errors
    ///
    /// When the file is not well-formed XML; nothing of it is added then.
    pub fn add_styles(&mut self, xml: &str) -> Result<(), roxmltree::Error> {
        let document = roxmltree::Document::parse(xml)?;
        for element in document.descendants().filter(roxmltree::Node::is_element) {
            let Some(name) = element.attribute("name") else {
                continue;
            };
            match element.tag_name().name() {
                "Constant" => {
                    if let Some(value) = element.attribute("val") {
                        self.constants.insert(name.into(), value.into());
                    }
                }
                "Style" => {
                    self.styles
                        .insert(name.into(), element.attribute("textcolor").map(Into::into));
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// A colour as markup writes it: `#Constant`, `rrggbb`, `aarrggbb` (the alpha
    /// dropped) or a gradient `rrggbb-rrggbb` (its top colour); `None` for anything else.
    #[must_use]
    pub fn color(&self, value: &str) -> Option<Color> {
        let mut value = value;
        for _ in 0..MAX_INDIRECTION {
            let Some(name) = value.strip_prefix('#') else {
                let top = value.split('-').next()?;
                let rgb = if top.len() == 8 { top.get(2..)? } else { top };
                return rgb.parse().ok();
            };
            value = self.constants.get(name)?;
        }
        None
    }

    /// The text colour of a font style, if it sets one.
    #[must_use]
    pub fn style(&self, name: &str) -> Option<Color> {
        self.color(self.styles.get(name)?.as_deref()?)
    }
}
