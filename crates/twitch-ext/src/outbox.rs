//! When the latest message goes out.

use std::num::NonZeroU32;
use std::time::{Duration, Instant};

use crate::message::Message;

/// Holds the latest message and decides when it goes out:
///
/// - a new message goes out [`Outbox::GAP`] after the last request at the earliest:
///   Twitch takes one message a second per channel;
/// - an unchanged one goes out again every [`Outbox::HEARTBEAT`], since PubSub hands
///   a viewer who just opened the extension only the messages sent after that;
/// - after a failed request, the next waits twice as long as the one before, from 2 s
///   up to [`Outbox::MAX_BACKOFF`], whatever the message.
///
/// It reads no clock: the caller says what time it is.
///
/// ```
/// use std::time::{Duration, Instant};
/// use twitch_ext::message::Message;
/// use twitch_ext::outbox::Outbox;
///
/// let mut outbox = Outbox::default();
/// let start = Instant::now();
/// outbox.update(Message::new(r#"{"s":"idle"}"#)?);
/// let due = outbox.due(start).expect("the first message goes at once");
/// assert_eq!(due.message().as_str(), r#"{"s":"idle"}"#);
/// due.delivered(start);
/// assert!(outbox.due(start + Duration::from_secs(9)).is_none());
/// assert!(outbox.due(start + Outbox::HEARTBEAT).is_some());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Default)]
pub struct Outbox(Option<Latest>);

/// The latest message and how the last request went.
#[derive(Debug)]
struct Latest {
    message: Message,
    last: Last,
}

/// The last request.
#[derive(Debug, Clone, Copy)]
enum Last {
    /// There was none.
    None,
    /// It delivered the latest message.
    Delivered { at: Instant },
    /// It delivered a message the latest one has replaced since.
    Superseded { at: Instant },
    /// It failed, and so did the `failures - 1` before it.
    Failed { at: Instant, failures: NonZeroU32 },
}

impl Outbox {
    /// The least time between two requests.
    pub const GAP: Duration = Duration::from_secs(1);
    /// How often an unchanged message goes out again.
    pub const HEARTBEAT: Duration = Duration::from_secs(10);
    /// The longest wait after failed requests.
    pub const MAX_BACKOFF: Duration = Duration::from_secs(60);

    /// The wait after `failures` failed requests in a row: 2 s, 4 s, 8 s, … up to
    /// [`Self::MAX_BACKOFF`].
    #[must_use]
    pub fn backoff(failures: NonZeroU32) -> Duration {
        let doubled = 1u32
            .checked_shl(failures.get())
            .map_or(Self::MAX_BACKOFF, |factor| Self::GAP.saturating_mul(factor));
        doubled.min(Self::MAX_BACKOFF)
    }

    /// Makes `message` the latest. One equal to the latest changes nothing.
    pub fn update(&mut self, message: Message) {
        match &mut self.0 {
            Some(latest) if latest.message == message => {}
            Some(latest) => {
                latest.message = message;
                if let Last::Delivered { at } = latest.last {
                    latest.last = Last::Superseded { at };
                }
            }
            None => {
                self.0 = Some(Latest {
                    message,
                    last: Last::None,
                });
            }
        }
    }

    /// The latest message, if it is time to send it at `now`. Say how the request
    /// went through the returned [`Due`].
    #[must_use = "a due message is sent and its outcome told through `Due`"]
    pub fn due(&mut self, now: Instant) -> Option<Due<'_>> {
        let latest = self.0.as_mut()?;
        let (at, wait) = match latest.last {
            Last::None => return Some(Due(latest)),
            Last::Delivered { at } => (at, Self::HEARTBEAT),
            Last::Superseded { at } => (at, Self::GAP),
            Last::Failed { at, failures } => (at, Self::backoff(failures)),
        };
        // Measured from `at` rather than as `at + wait`, which could overflow.
        (now.saturating_duration_since(at) >= wait).then_some(Due(latest))
    }
}

/// A message that is due: send it, then say how that went.
#[derive(Debug)]
#[must_use = "say how the request went: `delivered` or `failed`"]
pub struct Due<'a>(&'a mut Latest);

impl Due<'_> {
    /// The message to send.
    #[must_use]
    pub fn message(&self) -> &Message {
        &self.0.message
    }

    /// Twitch took it at `now`.
    pub fn delivered(self, now: Instant) {
        self.0.last = Last::Delivered { at: now };
    }

    /// The request failed at `now`. Returns how long the next one waits.
    pub fn failed(self, now: Instant) -> Duration {
        let failures = match self.0.last {
            Last::Failed { failures, .. } => failures.saturating_add(1),
            Last::None | Last::Delivered { .. } | Last::Superseded { .. } => NonZeroU32::MIN,
        };
        self.0.last = Last::Failed { at: now, failures };
        Outbox::backoff(failures)
    }
}
