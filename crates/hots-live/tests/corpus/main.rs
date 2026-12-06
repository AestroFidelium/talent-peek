//! Conformance on real game files from the local corpus. Every test here is ignored
//! unless asked for: `cargo nextest run --run-ignored only` (`tools/gate all` does it).

#[cfg(test)]
#[path = "../support/corpus.rs"]
mod corpus;
#[cfg(test)]
#[path = "../support/scoreboard.rs"]
mod scoreboard_support;

#[cfg(test)]
mod game;
#[cfg(test)]
mod lobby;
#[cfg(test)]
mod mpq;
#[cfg(test)]
mod save;
#[cfg(test)]
mod tracker;
#[cfg(test)]
mod versioned;
