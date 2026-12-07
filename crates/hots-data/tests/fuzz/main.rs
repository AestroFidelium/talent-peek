//! Parsers of the game's text on arbitrary input: they never panic and reject what is
//! malformed. Long campaigns: `cargo bolero test --test fuzz <name> -T 10min`.

#[cfg(test)]
mod constant;
#[cfg(test)]
mod formula;
#[cfg(test)]
mod markup;
#[cfg(test)]
mod path;
