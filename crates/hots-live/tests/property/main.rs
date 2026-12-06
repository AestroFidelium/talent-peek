//! Property tests: decoders checked against reference models.
//!
//! Modules are `#[cfg(test)]` so clippy treats their helpers as test code (`clippy.toml`
//! lets tests unwrap, index and panic).

#[cfg(test)]
#[path = "../support/mpq.rs"]
#[expect(
    dead_code,
    reason = "only the fuzz targets write archives the reader refuses"
)]
mod mpq_support;
#[cfg(test)]
#[path = "../support/versioned.rs"]
mod versioned_support;

#[cfg(test)]
mod mpq;
#[cfg(test)]
mod versioned;
