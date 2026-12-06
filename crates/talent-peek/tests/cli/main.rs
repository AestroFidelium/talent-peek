//! The binary as a user runs it.
//!
//! Modules are `#[cfg(test)]` so clippy treats their helpers as test code (`clippy.toml`
//! lets tests unwrap, index and panic).

#[cfg(test)]
mod arguments;
#[cfg(test)]
mod output;
