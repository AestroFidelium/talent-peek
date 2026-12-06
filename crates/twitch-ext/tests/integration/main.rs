//! The shell against a stand-in for Twitch's API on localhost.
//!
//! Modules are `#[cfg(test)]` so clippy treats their helpers as test code (`clippy.toml`
//! lets tests unwrap, index and panic).

#[cfg(test)]
#[path = "../support/token.rs"]
mod token_support;
#[cfg(test)]
#[path = "../support/twitch.rs"]
mod twitch_support;

#[cfg(test)]
mod publisher;
#[cfg(test)]
mod pubsub;
