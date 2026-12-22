//! Parsers of external input on arbitrary data: they never panic and reject what is
//! malformed. Long campaigns: `cargo bolero test --test fuzz <name> -T 10min`.

#[cfg(test)]
#[path = "../support/counters.rs"]
#[expect(
    dead_code,
    reason = "the fuzz targets only write pools, they never compare them"
)]
mod counters_support;
#[cfg(test)]
#[path = "../support/ids.rs"]
#[expect(
    dead_code,
    reason = "the fuzz targets need only the account handle parts"
)]
mod ids_support;
#[cfg(test)]
#[path = "../support/lobby.rs"]
mod lobby_support;
#[cfg(test)]
#[path = "../support/mpq.rs"]
mod mpq_support;
#[cfg(test)]
#[path = "../support/save.rs"]
#[expect(
    dead_code,
    reason = "the fuzz targets only write saves, they never compare them"
)]
mod save_support;
#[cfg(test)]
#[path = "../support/versioned.rs"]
#[expect(
    dead_code,
    reason = "the fuzz targets only encode values, they never compare them"
)]
mod versioned_support;

#[cfg(test)]
mod counters;
#[cfg(test)]
mod ids;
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
