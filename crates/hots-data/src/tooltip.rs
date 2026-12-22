//! A tooltip drawn as runs of coloured text, its numbers computed from the data.

use crate::data::{GameData, LookupError};
use crate::formula::{Formula, FormulaError};
use crate::hero::LevelScaling;
use crate::markup::{Markup, Piece, ValueSource, ValueTag};
use crate::number::Precision;
use crate::palette::{Color, Palette};

/// The only image talent tooltips show: the quest marker.
const QUEST_ICON: &str = "@UI/StormTalentInTextQuestIcon";

/// What a number that cannot be computed shows as.
const UNKNOWN: &str = "?";

/// What rendering reads.
#[derive(Debug, Clone, Copy)]
pub struct Context<'a> {
    /// The catalogs the formulas read.
    pub data: &'a GameData,
    /// The colours the markup names.
    pub palette: &'a Palette,
    /// The hero's level scaling: which numbers grow with its level.
    pub scaling: &'a LevelScaling,
}

/// The game's numbers are fixed-point, in steps of 1/4096.
const FIXED_POINT: f64 = 4096.0;

/// A number that grows with the hero's level, unrounded.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Growing {
    /// Its value at level 0, which the data holds; the game never shows it.
    pub value: f64,
    /// The fraction it grows by per level (`0.04`).
    pub per_level: f64,
    /// The decimals it shows.
    pub precision: Precision,
}

impl Growing {
    /// The number of a hero of `level`, as the game computes it: Uther's Holy Light heals
    /// for 362 in the data and 376 at level 1. The growth is a fixed-point number: 4 % is
    /// 164/4096, and Uther's 1975 Health in the data is 2500 at level 6, not 2499.
    ///
    /// ```
    /// use hots_data::number::Precision;
    /// use hots_data::tooltip::Growing;
    /// let heals = Growing { value: 362.0, per_level: 0.04, precision: Precision::default() };
    /// assert_eq!(heals.precision.format(heals.at(1)).as_deref(), Some("376"));
    /// ```
    #[must_use]
    pub fn at(&self, level: u8) -> f64 {
        let growth = (self.per_level * FIXED_POINT).round() / FIXED_POINT;
        self.value * (1.0 + growth).powi(i32::from(level))
    }
}

/// A run of the drawn tooltip.
#[derive(Debug, Clone, PartialEq)]
pub enum Run {
    /// Text, line breaks as `\n`; without a colour it takes the tooltip's own.
    Text {
        /// The text.
        text: String,
        /// Its colour, if the markup sets one.
        color: Option<Color>,
    },
    /// A number that grows with the hero's level.
    Growing {
        /// The number.
        number: Growing,
        /// Its colour, if the markup sets one.
        color: Option<Color>,
    },
    /// The quest marker.
    QuestIcon,
}

/// A drawn tooltip, and what in it could not be computed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Rendered {
    /// The runs, adjacent text of one colour merged.
    pub runs: Vec<Run>,
    /// Each number or image that was left out.
    pub failures: Vec<Failure>,
}

/// A number or image left out of a tooltip.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[error("{written:?}: {error}")]
pub struct Failure {
    /// The formula, constant or image path, as written.
    pub written: String,
    /// What went wrong with it.
    pub error: ValueError,
}

/// Why a number or image could not be drawn.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum ValueError {
    /// The formula is malformed.
    #[error(transparent)]
    Formula(#[from] FormulaError),
    /// The formula or constant reads what the data does not have.
    #[error(transparent)]
    Lookup(#[from] LookupError),
    /// The value is not a finite number (a division by zero).
    #[error("not a finite number")]
    NotFinite,
    /// A statistic of the running match, which the data does not hold.
    #[error("a statistic of the running match")]
    Statistic,
    /// An image the extension does not have.
    #[error("unknown image")]
    UnknownImage,
}

/// Draws `markup`. A number that cannot be computed (a statistic of the match among them)
/// shows as `?`, an unknown image is left out, and both are listed among the failures; an
/// unknown colour keeps the colour around it.
#[must_use]
pub fn render(markup: &Markup, context: &Context<'_>) -> Rendered {
    let mut rendered = Rendered::default();
    rendered.walk(markup, None, context);
    rendered
}

impl Rendered {
    fn walk(&mut self, markup: &Markup, color: Option<Color>, context: &Context<'_>) {
        for piece in markup.pieces() {
            match piece {
                Piece::Text(text) => self.push_text(text, color),
                Piece::Newline => self.push_text("\n", color),
                Piece::Color {
                    color: inner,
                    content,
                } => {
                    self.walk(content, context.palette.color(inner).or(color), context);
                }
                Piece::Style { name, content } => {
                    self.walk(content, context.palette.style(name).or(color), context);
                }
                Piece::Value(tag) => match number(tag, context) {
                    Ok(Number::Fixed(shown)) => self.push_text(&shown, color),
                    Ok(Number::Growing(number)) => self.runs.push(Run::Growing { number, color }),
                    Err(failure) => {
                        self.failures.push(failure);
                        self.push_text(UNKNOWN, color);
                    }
                },
                Piece::Image { path } if &**path == QUEST_ICON => self.runs.push(Run::QuestIcon),
                Piece::Image { path } => self.failures.push(Failure {
                    written: path.to_string(),
                    error: ValueError::UnknownImage,
                }),
            }
        }
    }

    fn push_text(&mut self, text: &str, color: Option<Color>) {
        if let Some(Run::Text {
            text: last,
            color: last_color,
        }) = self.runs.last_mut()
            && *last_color == color
        {
            last.push_str(text);
            return;
        }
        self.runs.push(Run::Text {
            text: text.to_owned(),
            color,
        });
    }
}

/// A computed number, and the fraction it grows by per level.
struct Computed {
    value: f64,
    per_level: Option<f64>,
}

/// A value tag's number.
enum Number {
    /// The same at every level, as shown.
    Fixed(String),
    Growing(Growing),
}

fn number(tag: &ValueTag, context: &Context<'_>) -> Result<Number, Failure> {
    let (source, computed) = match tag.source() {
        ValueSource::Formula(text) => (text, compute(text, context)),
        ValueSource::Constant(name) => (
            name,
            context
                .data
                .constant(name)
                .map(|value| Computed {
                    value,
                    per_level: None,
                })
                .map_err(ValueError::from),
        ),
        ValueSource::Statistic(name) => (name, Err(ValueError::Statistic)),
    };
    let failure = |error| Failure {
        written: source.to_string(),
        error,
    };
    let Computed { value, per_level } = computed.map_err(failure)?;
    let precision = tag.precision();
    let shown = precision
        .format(value)
        .ok_or_else(|| failure(ValueError::NotFinite))?;
    Ok(match per_level {
        Some(per_level) => Number::Growing(Growing {
            value,
            per_level,
            precision,
        }),
        None => Number::Fixed(shown),
    })
}

/// A formula's value, and how it grows with the hero's level: by a field's fraction when
/// it reads a growing field and grows by that much with it. Evaluated again with every
/// growing field grown, `Amount * 2` grows by 4 % with its `Amount`; a ratio of two growing
/// fields does not grow at all, and shows no scaling.
fn compute(text: &str, context: &Context<'_>) -> Result<Computed, ValueError> {
    let formula: Formula = text.parse().map_err(|error| match error {
        FormulaError::Statistic(_) => ValueError::Statistic,
        error => ValueError::Formula(error),
    })?;
    let value = formula.evaluate(&mut |field| context.data.number(field))?;
    let per_level = formula
        .refs()
        .find_map(|field| context.scaling.per_level(field))
        .filter(|fraction| {
            let grown = formula.evaluate(&mut |field| {
                let growth = 1.0 + context.scaling.per_level(field).unwrap_or(0.0);
                context.data.number(field).map(|value| value * growth)
            });
            grown.is_ok_and(|grown| {
                (grown - value * (1.0 + fraction)).abs() <= 1e-9 * value.abs().max(1.0)
            })
        });
    Ok(Computed { value, per_level })
}
