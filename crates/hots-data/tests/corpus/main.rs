//! Conformance on the game's own data, extracted into the local corpus. Every test here is
//! ignored unless asked for: `cargo nextest run --run-ignored only` (`tools/gate all`).

#[cfg(test)]
#[path = "../support/corpus.rs"]
mod corpus;

#[cfg(test)]
mod abilities;
#[cfg(test)]
mod talents;
#[cfg(test)]
mod tree;
