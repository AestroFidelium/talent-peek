//! Property tests: decoders and the match state checked against reference models.
//!
//! Modules are `#[cfg(test)]` so clippy treats their helpers as test code (`clippy.toml`
//! lets tests unwrap, index and panic).

#[cfg(test)]
#[path = "../support/counters.rs"]
mod counters_support;
#[cfg(test)]
#[path = "../support/game.rs"]
mod game_support;
#[cfg(test)]
#[path = "../support/ids.rs"]
mod ids_support;
#[cfg(test)]
#[path = "../support/lobby.rs"]
mod lobby_support;
#[cfg(test)]
#[path = "../support/model.rs"]
mod model_support;
#[cfg(test)]
#[path = "../support/mpq.rs"]
#[expect(
    dead_code,
    reason = "only the fuzz targets write archives the reader refuses"
)]
mod mpq_support;
#[cfg(test)]
#[path = "../support/save.rs"]
mod save_support;
#[cfg(test)]
#[path = "../support/tracker.rs"]
mod tracker_support;
#[cfg(test)]
#[path = "../support/versioned.rs"]
mod versioned_support;

#[cfg(test)]
mod counters;
#[cfg(test)]
mod game;
#[cfg(test)]
mod ids;
#[cfg(test)]
mod lobby;
#[cfg(test)]
mod mpq;
#[cfg(test)]
mod quest_counters;
#[cfg(test)]
mod save;
#[cfg(test)]
mod snapshot;
#[cfg(test)]
mod solo_kills;
#[cfg(test)]
mod tracker;
#[cfg(test)]
mod vehicles;
#[cfg(test)]
mod versioned;
