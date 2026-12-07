//! How a tooltip shows a number.

use std::str::FromStr;

/// How many decimals a tooltip's number shows (`precision="2"`): at most nine. Without
/// one the game shows a whole number, so the default is zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Precision(u8);

/// Why a string is not a [`Precision`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0:?} is not a precision (a digit)")]
pub struct PrecisionError(Box<str>);

impl Precision {
    /// Two decimals.
    pub const HUNDREDTHS: Self = Self(2);

    /// The precision of `digits` decimals, if that is at most nine.
    #[must_use]
    pub fn new(digits: u8) -> Option<Self> {
        (digits <= 9).then_some(Self(digits))
    }

    /// The number of decimals.
    #[must_use]
    pub fn digits(self) -> u8 {
        self.0
    }

    /// `value` rounded to this many decimals, halves away from zero.
    #[must_use]
    pub fn round(self, value: f64) -> f64 {
        let scale = 10f64.powi(i32::from(self.0));
        (value * scale).round() / scale
    }

    /// `value` as the tooltip shows it: rounded, without trailing zeros; `None` when it is
    /// not a finite number.
    ///
    /// ```
    /// use hots_data::number::Precision;
    /// assert_eq!(Precision::default().format(3.875).as_deref(), Some("4"));
    /// assert_eq!(Precision::new(2).unwrap().format(0.5).as_deref(), Some("0.5"));
    /// ```
    #[must_use]
    pub fn format(self, value: f64) -> Option<String> {
        let rounded = self.round(value);
        if !rounded.is_finite() {
            return None;
        }
        let mut text = format!("{rounded:.*}", usize::from(self.0));
        if text.contains('.') {
            let kept = text.trim_end_matches('0').trim_end_matches('.').len();
            text.truncate(kept);
        }
        if text == "-0" {
            text.remove(0);
        }
        Some(text)
    }
}

impl FromStr for Precision {
    type Err = PrecisionError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mut chars = text.chars();
        match (chars.next().and_then(|c| c.to_digit(10)), chars.next()) {
            (Some(digit), None) => u8::try_from(digit).ok().and_then(Self::new),
            _ => None,
        }
        .ok_or_else(|| PrecisionError(text.into()))
    }
}
