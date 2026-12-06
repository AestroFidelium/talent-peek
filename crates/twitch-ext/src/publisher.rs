//! Keeping a channel's viewers up to date: what the outbox decides, carried out.

use std::error::Error;
use std::time::Instant;

use crate::message::Message;
use crate::outbox::Outbox;
use crate::pubsub::{PubSub, SendError};

/// Sends the latest text to a channel's viewers when the [`Outbox`] says so.
#[derive(Debug)]
pub struct Publisher {
    pubsub: PubSub,
    outbox: Outbox,
}

impl Publisher {
    /// Sends through `pubsub`; nothing is due before the first [`Publisher::update`].
    #[must_use]
    pub fn new(pubsub: PubSub) -> Self {
        Self {
            pubsub,
            outbox: Outbox::default(),
        }
    }

    /// Takes `text` as the latest. One over the message limit is logged and dropped:
    /// viewers keep the one before.
    pub fn update(&mut self, text: impl Into<Box<str>>) {
        match Message::new(text) {
            Ok(message) => self.outbox.update(message),
            Err(error) => tracing::error!(%error, "dropped a text too large for Twitch"),
        }
    }

    /// Sends the latest text if it is due at `now`. A failure that a later try may get
    /// past is logged, and the outbox schedules the retry.
    ///
    /// # Errors
    ///
    /// [`SendError::Refused`], when Twitch refuses the request for good.
    pub fn tick(&mut self, now: Instant) -> Result<(), SendError> {
        let Some(due) = self.outbox.due(now) else {
            return Ok(());
        };
        // `now` stands for the time the request went out: requests go one at a time,
        // so the gap between their starts is what Twitch sees.
        match self.pubsub.send(due.message()) {
            Ok(()) => {
                due.delivered(now);
                tracing::debug!("sent to Twitch");
                Ok(())
            }
            Err(error @ SendError::Refused { .. }) => Err(error),
            Err(error) => {
                let retry_in = due.failed(now);
                // As `dyn Error`, the log shows the error's causes too.
                let error: &dyn Error = &error;
                tracing::warn!(error, ?retry_in, "Twitch did not take the text");
                Ok(())
            }
        }
    }
}
