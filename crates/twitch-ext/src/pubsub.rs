//! Sending a message to a channel's viewers: Twitch's "Send Extension PubSub
//! Message", `POST /helix/extensions/pubsub`.

use std::io::Read;
use std::time::{Duration, SystemTime};

use ureq::http::StatusCode;

use crate::extension::Extension;
use crate::id::UserId;
use crate::jwt::broadcast_token;
use crate::message::Message;

/// Where Twitch's API is.
pub const TWITCH_API: &str = "https://api.twitch.tv";

/// How long a request may take, all told.
const TIMEOUT: Duration = Duration::from_secs(10);
/// How much of an error answer is read.
const ANSWER_LIMIT: u64 = 4096;
/// How much of an error answer that is not Twitch's JSON shows in the error.
const REASON_LIMIT: usize = 200;

/// Sends an extension's PubSub messages to the viewers of one channel.
#[derive(Debug)]
pub struct PubSub {
    agent: ureq::Agent,
    url: Box<str>,
    extension: Extension,
    channel: UserId,
}

/// Why a message did not go out.
#[derive(Debug, thiserror::Error)]
pub enum SendError {
    /// The request did not get an answer: no network, no connection, a timeout.
    #[error("the request to Twitch went unanswered")]
    Transport(#[source] Box<ureq::Error>),
    /// Twitch could not take the message now: too many requests, or its own failure.
    /// A later try may go through.
    #[error("Twitch is busy ({status}): {reason}")]
    Busy {
        /// The HTTP status.
        status: u16,
        /// What Twitch said.
        reason: Box<str>,
    },
    /// Twitch refused the message as too large. A smaller one may go through.
    #[error("Twitch refused the message as too large: {reason}")]
    TooLarge {
        /// What Twitch said.
        reason: Box<str>,
    },
    /// Twitch refused the request: the extension's ids or secret, or the channel, are
    /// wrong, or the clock is. Trying again does not help.
    #[error("Twitch refused the message ({status}): {reason}")]
    Refused {
        /// The HTTP status.
        status: u16,
        /// What Twitch said.
        reason: Box<str>,
    },
}

impl PubSub {
    /// Sends to the viewers of `channel` through the API at `api`, such as
    /// [`TWITCH_API`] (no trailing slash).
    #[must_use]
    pub fn new(api: &str, extension: Extension, channel: UserId) -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(TIMEOUT))
            // Error answers are sorted out here, from their status and Twitch's reason.
            .http_status_as_error(false)
            // Twitch's API does not redirect: a redirect means `api` is wrong.
            .max_redirects(0)
            .build()
            .new_agent();
        Self {
            agent,
            url: format!("{api}/helix/extensions/pubsub").into(),
            extension,
            channel,
        }
    }

    /// Sends `message`, signed with a fresh token.
    ///
    /// # Errors
    ///
    /// When Twitch does not take it; [`SendError`] tells whether a later try may.
    pub fn send(&self, message: &Message) -> Result<(), SendError> {
        let token = broadcast_token(&self.extension, &self.channel, SystemTime::now());
        let body = serde_json::json!({
            "target": ["broadcast"],
            "broadcaster_id": self.channel.as_str(),
            "is_global_broadcast": false,
            "message": message.as_str(),
        });
        let mut response = self
            .agent
            .post(&*self.url)
            .header("Authorization", format!("Bearer {}", token.as_str()))
            .header("Client-Id", self.extension.client_id.as_str())
            .content_type("application/json")
            .send(body.to_string())
            .map_err(|error| SendError::Transport(Box::new(error)))?;
        let status = response.status();
        if status.is_success() {
            return Ok(());
        }
        let mut answer = Vec::new();
        let mut body = response.body_mut().as_reader().take(ANSWER_LIMIT);
        // An answer that does not read is dropped: the status's name stands in for it.
        if body.read_to_end(&mut answer).is_err() {
            answer.clear();
        }
        let reason = reason(&answer, status);
        Err(match status.as_u16() {
            422 => SendError::TooLarge { reason },
            429 | 500..=599 => SendError::Busy {
                status: status.as_u16(),
                reason,
            },
            status => SendError::Refused { status, reason },
        })
    }
}

/// What Twitch said: the `message` of its JSON error, else the start of the answer,
/// else the name of the status.
fn reason(answer: &[u8], status: StatusCode) -> Box<str> {
    if let Ok(serde_json::Value::Object(error)) = serde_json::from_slice(answer)
        && let Some(serde_json::Value::String(message)) = error.get("message")
    {
        return message.as_str().into();
    }
    let text = String::from_utf8_lossy(answer);
    let text = text.trim();
    if text.is_empty() {
        return status
            .canonical_reason()
            .unwrap_or("no reason given")
            .into();
    }
    if text.len() <= REASON_LIMIT {
        return text.into();
    }
    let cut = text.floor_char_boundary(REASON_LIMIT);
    format!("{}…", text.get(..cut).unwrap_or_default()).into()
}
