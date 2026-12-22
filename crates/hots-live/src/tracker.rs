//! The tracker stream, `replay.tracker.events`: what happens in a match (players
//! joining, talents, levels, deaths, units), written while the match runs.
//!
//! The file is not compressed: it is a plain run of frames (delta game loops, event
//! id, event) in the versioned format. The game appends to it a 4 KiB page at a time, so
//! its end may cut a frame; [`TrackerTail`] takes the file as it grows and hands out
//! whole frames, and [`TrackerEvent::decode`] reads the events this crate follows.

mod event;
mod tail;
mod unit;

pub use event::{EventError, TrackerEvent};
pub use tail::{Frame, StreamError, TrackerTail};
pub use unit::{UnitEvent, UnitTag, Vehicle};

/// A point in game time, counted in game loops (16 a second) from the start of the
/// match.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GameLoop(u32);

impl GameLoop {
    /// The point `loops` game loops after the start.
    #[must_use]
    pub fn new(loops: u32) -> Self {
        Self(loops)
    }

    /// Game loops since the start.
    #[must_use]
    pub fn get(self) -> u32 {
        self.0
    }

    /// The point `loops` game loops later.
    #[must_use]
    pub fn after(self, loops: u32) -> Self {
        Self(self.0.saturating_add(loops))
    }
}
