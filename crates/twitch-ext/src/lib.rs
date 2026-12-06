//! twitch-ext: send a Twitch extension's PubSub messages to one channel's viewers,
//! from the broadcaster's own machine instead of an extension backend server.
//!
//! - What identifies the extension: its [`id`]s and its [`secret`], together an
//!   [`Extension`]. A request carries a [`jwt`] signed with the secret.
//! - The pure core: a [`Message`] (at most 5 KB) and the [`Outbox`], which decides
//!   when the latest message goes out: within Twitch's rate limit, again every few
//!   seconds for viewers who just opened the extension, later after a failure.
//! - The thin shell: [`PubSub`] sends a message over HTTPS, and the [`Publisher`]
//!   sends what the outbox says when it says.
//!
//! [`Extension`]: extension::Extension
//! [`Message`]: message::Message
//! [`Outbox`]: outbox::Outbox
//! [`PubSub`]: pubsub::PubSub
//! [`Publisher`]: publisher::Publisher

pub mod extension;
pub mod id;
pub mod jwt;
pub mod message;
pub mod outbox;
pub mod publisher;
pub mod pubsub;
pub mod secret;
