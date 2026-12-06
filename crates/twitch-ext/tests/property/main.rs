//! Property tests: ids, signing and the outbox, checked against invariants and models.
//!
//! Modules are `#[cfg(test)]` so clippy treats their helpers as test code (`clippy.toml`
//! lets tests unwrap, index and panic).

#[cfg(test)]
#[path = "../support/ids.rs"]
mod ids_support;
#[cfg(test)]
#[path = "../support/outbox.rs"]
mod outbox_support;
#[cfg(test)]
#[path = "../support/token.rs"]
mod token_support;

#[cfg(test)]
mod ids;
#[cfg(test)]
mod jwt;
#[cfg(test)]
mod message;
#[cfg(test)]
mod outbox;
#[cfg(test)]
mod secret;
