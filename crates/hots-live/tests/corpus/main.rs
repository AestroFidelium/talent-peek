//! Conformance on real game files from the local corpus. Every test here is ignored
//! unless asked for: `cargo nextest run --run-ignored only` (`tools/gate all` does it).

#[cfg(test)]
#[path = "../support/corpus.rs"]
mod corpus;

#[cfg(test)]
mod mpq;
#[cfg(test)]
mod versioned;
