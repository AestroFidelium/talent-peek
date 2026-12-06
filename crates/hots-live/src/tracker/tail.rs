//! Whole frames out of a stream that arrives in pieces.

use crate::format::versioned::{DecodeError, Reader, Value};

use super::GameLoop;

/// The longest a frame may run while it is still incomplete. Real frames are at most
/// a few KiB (the end-of-match scoreboard is the largest); anything longer is a stream
/// that went wrong, not one still being written.
const MAX_PENDING: usize = 1 << 20;

/// One frame of the stream: an event and when it happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    game_loop: GameLoop,
    id: i64,
    event: Value,
}

impl Frame {
    /// When the event happened.
    #[must_use]
    pub fn game_loop(&self) -> GameLoop {
        self.game_loop
    }

    /// The kind of event, by the protocol's event id.
    #[must_use]
    pub fn id(&self) -> i64 {
        self.id
    }

    /// The event's data.
    #[must_use]
    pub fn event(&self) -> &Value {
        &self.event
    }
}

/// Why a stream cannot be read on.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StreamError {
    /// The bytes are not in the versioned format.
    #[error("not a tracker stream: {0}")]
    Malformed(DecodeError),
    /// A frame is not a game-loop delta, an event id and an event.
    #[error("the frame at stream byte {at} is not delta, event id, event")]
    BadFrame {
        /// Where the frame starts in the stream.
        at: u64,
    },
    /// A frame runs on past any real one.
    #[error("a frame runs longer than {MAX_PENDING} bytes")]
    Overlong,
}

/// Takes a tracker stream piece by piece, as the file grows, and hands out each frame
/// once it is whole.
///
/// ```
/// use hots_live::tracker::TrackerTail;
///
/// // Delta 0, event id 10, an empty struct; then the first byte of the next frame.
/// let stream = [0x03, 0x00, 0x09, 0x00, 0x09, 0x14, 0x05, 0x00];
/// let mut tail = TrackerTail::default();
/// assert_eq!(tail.feed(&stream[..5])?.len(), 0);
/// assert_eq!(tail.feed(&stream[5..])?.len(), 1);
/// assert_eq!(tail.fed(), 8);
/// # Ok::<(), hots_live::tracker::StreamError>(())
/// ```
#[derive(Debug, Clone, Default)]
pub struct TrackerTail {
    /// Bytes of a frame that is not whole yet.
    pending: Vec<u8>,
    /// Where `pending` starts in the stream.
    pending_at: u64,
    game_loop: GameLoop,
}

enum FrameError {
    Decode(DecodeError),
    Shape,
}

impl From<DecodeError> for FrameError {
    fn from(error: DecodeError) -> Self {
        Self::Decode(error)
    }
}

impl TrackerTail {
    /// How many bytes of the stream have been fed: where the next piece starts.
    #[must_use]
    pub fn fed(&self) -> u64 {
        self.pending_at + self.pending.len() as u64
    }

    /// Takes the next piece of the stream and returns the frames it completes.
    ///
    /// # Errors
    ///
    /// When the stream is broken. The frames of this piece before the break are not
    /// handed out, and the tail cannot read on: a new stream (the next match) needs a
    /// new tail.
    pub fn feed(&mut self, piece: &[u8]) -> Result<Vec<Frame>, StreamError> {
        self.pending.extend_from_slice(piece);
        let mut reader = Reader::new(&self.pending);
        let mut frames = Vec::new();
        let mut whole = 0;
        loop {
            match read_frame(&mut reader) {
                Ok((delta, id, event)) => {
                    self.game_loop = self.game_loop.after(delta);
                    frames.push(Frame {
                        game_loop: self.game_loop,
                        id,
                        event,
                    });
                    whole = reader.position();
                }
                Err(FrameError::Decode(DecodeError::Truncated)) => break,
                Err(FrameError::Decode(error)) => return Err(StreamError::Malformed(error)),
                Err(FrameError::Shape) => {
                    return Err(StreamError::BadFrame {
                        at: self.pending_at + whole as u64,
                    });
                }
            }
        }
        self.pending.drain(..whole);
        self.pending_at += whole as u64;
        if self.pending.len() > MAX_PENDING {
            return Err(StreamError::Overlong);
        }
        Ok(frames)
    }
}

fn read_frame(reader: &mut Reader<'_>) -> Result<(u32, i64, Value), FrameError> {
    let delta = reader.parse()?;
    let id = reader.parse()?;
    let event = reader.parse()?;
    let delta = match delta {
        Value::Choice(_, delta) => delta.as_int().and_then(|d| u32::try_from(d).ok()),
        _ => None,
    };
    match (delta, id.as_int()) {
        (Some(delta), Some(id)) => Ok((delta, id, event)),
        _ => Err(FrameError::Shape),
    }
}
