//! The game's string tables (`GameStrings.txt`): one `key=value` line per string.

use std::collections::HashMap;
use std::convert::Infallible;
use std::str::FromStr;

/// Strings by key: `Button/Name/OrpheaGrowingNightmare` → `Growing Nightmare`.
#[derive(Debug, Clone, Default)]
pub struct GameStrings(HashMap<Box<str>, Box<str>>);

impl GameStrings {
    /// The string for `key`.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&str> {
        self.0.get(key).map(|value| &**value)
    }

    /// Adds a later table's strings, which replace those with the same key.
    pub fn extend(&mut self, later: Self) {
        self.0.extend(later.0);
    }
}

impl FromStr for GameStrings {
    type Err = Infallible;

    /// Any text reads: a line without `=` holds no string, and a later line with the same
    /// key wins. A value runs to the end of its line, `=` and all.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let text = text.strip_prefix('\u{FEFF}').unwrap_or(text);
        Ok(Self(
            text.lines()
                .filter_map(|line| line.split_once('='))
                .filter(|(key, _)| !key.is_empty())
                .map(|(key, value)| (key.into(), value.into()))
                .collect(),
        ))
    }
}
