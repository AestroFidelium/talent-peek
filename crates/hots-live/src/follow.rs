//! Following a match: what the watcher finds goes into the game, and the game's
//! snapshot comes out whenever it changes.

use std::error::Error;
use std::fmt;

use crate::game::{Game, TransitionError};
use crate::snapshot::Snapshot;
use crate::watch::{GameFolders, Watcher};

/// Follows the match the game is playing.
///
/// ```no_run
/// use std::path::Path;
/// use hots_live::follow::Follower;
/// use hots_live::watch::GameFolders;
///
/// let mut follower = Follower::new(GameFolders::in_prefix(Path::new("/home/me/Games/umu/umu-default")));
/// loop {
///     if let Some(snapshot) = follower.poll() {
///         println!("{:?} with {} players", snapshot.phase, snapshot.players.len());
///     }
///     std::thread::sleep(std::time::Duration::from_secs(1));
/// }
/// ```
#[derive(Debug)]
pub struct Follower {
    watcher: Watcher,
    game: Game,
    published: Option<Snapshot>,
}

impl Follower {
    /// A follower of the game that writes to `folders`.
    #[must_use]
    pub fn new(folders: GameFolders) -> Self {
        Self {
            watcher: Watcher::new(folders),
            game: Game::default(),
            published: None,
        }
    }

    /// Takes in what the game wrote since the last poll. Returns the snapshot when it
    /// differs from the one returned last (the first poll always returns one).
    ///
    /// Files that do not read and inputs that do not fit the match are logged, not
    /// returned: the next poll goes on regardless.
    pub fn poll(&mut self) -> Option<&Snapshot> {
        for found in self.watcher.poll() {
            match found.map(|input| self.game.on(input)) {
                Ok(Ok(())) => {}
                Ok(Err(TransitionError::ForeignSave)) => {
                    tracing::debug!("ignored a rejoin save of another match");
                }
                Ok(Err(error)) => tracing::warn!(%error, "an input does not fit the match"),
                Err(error) => {
                    tracing::warn!(error = %Chain(&error), "cannot read the game's files");
                }
            }
        }
        let snapshot = self.game.snapshot();
        if self.published.as_ref() == Some(&snapshot) {
            return None;
        }
        Some(self.published.insert(snapshot))
    }
}

/// An error with its causes, `outer: inner: innermost`.
struct Chain<'a>(&'a dyn Error);

impl fmt::Display for Chain<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)?;
        let mut source = self.0.source();
        while let Some(error) = source {
            write!(f, ": {error}")?;
            source = error.source();
        }
        Ok(())
    }
}
