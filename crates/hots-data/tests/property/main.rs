//! Property tests: parsers and the computation of numbers, checked against models.
//!
//! Modules are `#[cfg(test)]` so clippy treats their helpers as test code (`clippy.toml`
//! lets tests unwrap, index and panic).

#[cfg(test)]
#[path = "../support/constant.rs"]
mod constant_support;
#[cfg(test)]
#[path = "../support/formula.rs"]
mod formula_support;
#[cfg(test)]
#[path = "../support/markup.rs"]
mod markup_support;
#[cfg(test)]
#[path = "../support/path.rs"]
mod path_support;
#[cfg(test)]
#[path = "../support/plain.rs"]
mod plain_support;

#[cfg(test)]
mod appended;
#[cfg(test)]
mod catalog;
#[cfg(test)]
mod constant;
#[cfg(test)]
mod cooldown;
#[cfg(test)]
mod formula;
#[cfg(test)]
mod growing;
#[cfg(test)]
mod markup;
#[cfg(test)]
mod number;
#[cfg(test)]
mod path;
#[cfg(test)]
mod upgraded;
