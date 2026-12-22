//! The shell on real folders: what it reports as the game writes its files.
//!
//! Modules are `#[cfg(test)]` so clippy treats their helpers as test code (`clippy.toml`
//! lets tests unwrap, index and panic).

#[cfg(test)]
#[path = "../support/counters.rs"]
#[expect(
    dead_code,
    reason = "the shell tests only write pools, they never compare them"
)]
mod counters_support;
#[cfg(test)]
#[path = "../support/folders.rs"]
mod folders_support;
#[cfg(test)]
#[path = "../support/ids.rs"]
mod ids_support;
#[cfg(test)]
#[path = "../support/lobby.rs"]
mod lobby_support;
#[cfg(test)]
#[path = "../support/mpq.rs"]
#[expect(
    dead_code,
    reason = "only the fuzz targets write archives the reader refuses"
)]
mod mpq_support;
#[cfg(test)]
#[path = "../support/save.rs"]
#[expect(
    dead_code,
    reason = "the shell tests write saves, they never seat players by hand"
)]
mod save_support;
#[cfg(test)]
#[path = "../support/streams.rs"]
mod streams_support;
#[cfg(test)]
#[path = "../support/tracker.rs"]
mod tracker_support;
#[cfg(test)]
#[path = "../support/versioned.rs"]
#[expect(dead_code, reason = "the shell tests only encode values")]
mod versioned_support;

#[cfg(test)]
mod follow;
#[cfg(test)]
mod watch;
