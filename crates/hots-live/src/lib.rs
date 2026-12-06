//! hots-live: follow a Heroes of the Storm match live from the files the game client
//! writes while it plays.
//!
//! - The game's files: [`lobby`] (who is in the match), [`tracker`] (what happens, as
//!   it happens) and [`save`] (each player's running totals), on top of [`format`],
//!   Blizzard's "versioned" serialization and the MPQ archive. The format decoders are
//!   adapted from the `hots-replay` crate of `hots-smurf-finder`; they are copied, not
//!   shared, so this public repository builds on its own.
//! - The pure core: [`game`], a state machine over what those files report, and the
//!   [`snapshot`] of it that is published.
//! - The thin shell: [`watch`] polls the game's folders, [`follow`] feeds what it finds
//!   to the game and hands out each new snapshot.

pub mod follow;
pub mod format;
pub mod game;
pub mod lobby;
pub mod player;
pub mod save;
pub mod snapshot;
pub mod toon;
pub mod tracker;
pub mod watch;
