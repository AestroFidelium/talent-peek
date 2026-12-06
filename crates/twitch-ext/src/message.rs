//! What a PubSub message carries.

/// The text of a PubSub message: at most [`Message::MAX_LEN`] bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message(Box<str>);

/// A text over [`Message::MAX_LEN`] bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("a message of {len} bytes is over Twitch's limit of {max}", max = Message::MAX_LEN)]
pub struct MessageTooLarge {
    /// The text's length in bytes.
    pub len: usize,
}

impl Message {
    /// Twitch's limit: "5 KB". Its documentation does not say whether it counts the
    /// text or the text as escaped into the request's JSON; this is the text.
    pub const MAX_LEN: usize = 5 * 1024;

    /// A message of `text`.
    ///
    /// # Errors
    ///
    /// When `text` is over [`Self::MAX_LEN`] bytes.
    pub fn new(text: impl Into<Box<str>>) -> Result<Self, MessageTooLarge> {
        let text = text.into();
        if text.len() > Self::MAX_LEN {
            return Err(MessageTooLarge { len: text.len() });
        }
        Ok(Self(text))
    }

    /// The text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
