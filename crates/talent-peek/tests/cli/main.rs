//! The binary as a user runs it.
//!
//! The Twitch tests run it against a fake Secret Service on a private D-Bus
//! (`support/keyring.rs`) and a fake Twitch API on localhost, shared with `twitch-ext`.
//!
//! Modules are `#[cfg(test)]` so clippy treats their helpers as test code (`clippy.toml`
//! lets tests unwrap, index and panic).

#[cfg(test)]
#[path = "../support/keyring.rs"]
mod keyring_support;
#[cfg(test)]
#[path = "../../../twitch-ext/tests/support/token.rs"]
mod token_support;
#[cfg(test)]
#[path = "../../../twitch-ext/tests/support/twitch.rs"]
#[expect(
    dead_code,
    reason = "the binary's tests need the fake's address and what requests carry, not \
              the library tests' helpers"
)]
mod twitch_support;

#[cfg(test)]
mod arguments;
#[cfg(test)]
mod output;
#[cfg(test)]
mod twitch;
