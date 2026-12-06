//! hots-live: follow a Heroes of the Storm match live from the files the game client
//! writes while it plays.
//!
//! - [`format`]: Blizzard's "versioned" serialization and the MPQ archive, which the
//!   game's files are written in. The decoders are adapted from the `hots-replay` crate
//!   of `hots-smurf-finder`; they are copied, not shared, so this public repository
//!   builds on its own.

pub mod format;
