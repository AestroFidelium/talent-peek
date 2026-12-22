//! Conformance on the game's own data, extracted into the local corpus. Every test here is
//! ignored unless asked for: `cargo nextest run --run-ignored only` (`tools/gate all`).

#[cfg(test)]
#[path = "../support/corpus.rs"]
mod corpus;
#[cfg(test)]
#[path = "../support/plain.rs"]
mod plain_support;

#[cfg(test)]
mod abilities;
#[cfg(test)]
mod counting;
#[cfg(test)]
mod levels;
#[cfg(test)]
mod quests;
#[cfg(test)]
mod talents;
#[cfg(test)]
mod tree;
#[cfg(test)]
mod vehicles;
