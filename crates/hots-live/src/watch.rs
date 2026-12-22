//! The shell: watches the folders the game writes to and turns what appears there into
//! [`Input`]s for the [`Game`](crate::game::Game).
//!
//! Polling, not file notifications: under Wine the game's writes reach the Linux file
//! system as ordinary writes, and a poll a second costs a few `stat` calls.

mod accounts;
mod saves;
mod stamp;

use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use crate::format::mpq::Archive;
use crate::game::Input;
use crate::lobby::{Lobby, LobbyError};
use crate::save::{Counters, CountersError, RejoinSave, SaveError};
use crate::toon::ToonHandle;
use crate::tracker::{EventError, StreamError, TrackerEvent, TrackerTail};

use stamp::Stamp;

/// The lobby file: written once, whole, as a match loads.
const LOBBY: &str = "replay.server.battlelobby";
/// The tracker stream: appended to while the match runs.
const TRACKER: &str = "replay.tracker.events";

/// Where the game writes what the shell reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameFolders {
    replay: PathBuf,
    accounts: PathBuf,
}

impl GameFolders {
    /// `replay` is the folder the game writes the running match's replay files to
    /// (`TempWriteReplayP1`); `accounts` holds a folder per account, with the rejoin
    /// saves in `<id>/<handle>/Saves/Rejoin`.
    #[must_use]
    pub fn new(replay: PathBuf, accounts: PathBuf) -> Self {
        Self { replay, accounts }
    }

    /// The folders of a game run in the Wine prefix `prefix`, as Proton and umu set
    /// one up (the Windows user is `steamuser`).
    #[must_use]
    pub fn in_prefix(prefix: &Path) -> Self {
        let user = prefix.join("drive_c/users/steamuser");
        Self::new(
            user.join("AppData/Local/Temp/Heroes of the Storm/TempWriteReplayP1"),
            user.join("Documents/Heroes of the Storm/Accounts"),
        )
    }

    /// The running match's replay folder.
    #[must_use]
    pub fn replay(&self) -> &Path {
        &self.replay
    }

    /// The accounts folder.
    #[must_use]
    pub fn accounts(&self) -> &Path {
        &self.accounts
    }
}

/// Something the shell could not make sense of. None of these stop it: it reports
/// them and goes on with the next poll.
#[derive(Debug, thiserror::Error)]
pub enum WatchError {
    /// A file could not be read; a lobby is tried again at the next poll.
    #[error("cannot read {}", path.display())]
    Read {
        /// The file.
        path: PathBuf,
        /// Why.
        #[source]
        error: io::Error,
    },
    /// The lobby file has no players; the match goes on without names.
    #[error("cannot read the players' names from the lobby file")]
    Lobby(#[source] LobbyError),
    /// The tracker stream is broken. It is left alone until the next match.
    #[error("the tracker stream is broken; it is left until the next match")]
    Stream(#[source] StreamError),
    /// A tracker event could not be read; the stream goes on.
    #[error("cannot read a tracker event")]
    Event(#[source] EventError),
    /// A rejoin save could not be read.
    #[error("cannot read the rejoin save {}", path.display())]
    Save {
        /// The save.
        path: PathBuf,
        /// Why.
        #[source]
        error: SaveError,
    },
    /// The counters of a rejoin save could not be read; its totals were.
    #[error("cannot read the quests' counters in the rejoin save {}", path.display())]
    Counters {
        /// The save.
        path: PathBuf,
        /// Why.
        #[source]
        error: CountersError,
    },
    /// The tracker stream got shorter without a new lobby: it is read again from the
    /// start.
    #[error("the tracker stream shrank; reading it again from the start")]
    StreamRestarted,
}

/// How far the tracker stream is read.
#[derive(Debug)]
enum Stream {
    Reading(TrackerTail),
    /// Broken: nothing more is read until the next match.
    Broken,
}

/// Watches the game's folders.
#[derive(Debug)]
pub struct Watcher {
    folders: GameFolders,
    /// The lobby file last read: a different one is a new match.
    lobby: Option<Stamp>,
    stream: Stream,
    /// The rejoin save last read.
    save: Option<(PathBuf, Stamp)>,
    /// The accounts last reported.
    accounts: BTreeSet<ToonHandle>,
}

impl Watcher {
    /// A watcher that has read nothing yet: its first poll reports everything the
    /// folders hold, so it can start mid-match.
    #[must_use]
    pub fn new(folders: GameFolders) -> Self {
        Self {
            folders,
            lobby: None,
            stream: Stream::Reading(TrackerTail::default()),
            save: None,
            accounts: BTreeSet::new(),
        }
    }

    /// What the game wrote since the last poll, in the order it matters: the accounts
    /// on this machine when they changed, a new match, then its events, then the
    /// newest save.
    pub fn poll(&mut self) -> Vec<Result<Input, WatchError>> {
        let mut found = Vec::new();
        self.poll_accounts(&mut found);
        self.poll_lobby(&mut found);
        self.poll_stream(&mut found);
        self.poll_saves(&mut found);
        found
    }

    fn poll_accounts(&mut self, found: &mut Vec<Result<Input, WatchError>>) {
        let accounts = accounts::on_this_machine(&self.folders.accounts);
        if accounts != self.accounts {
            self.accounts.clone_from(&accounts);
            found.push(Ok(Input::Accounts(accounts)));
        }
    }

    fn poll_lobby(&mut self, found: &mut Vec<Result<Input, WatchError>>) {
        let path = self.folders.replay.join(LOBBY);
        let read = Stamp::of(&path).and_then(|stamp| match stamp {
            Some(stamp) if self.lobby != Some(stamp) => Ok(Some((stamp, fs::read(&path)?))),
            _ => Ok(None),
        });
        match read {
            Ok(Some((stamp, bytes))) => {
                self.lobby = Some(stamp);
                self.stream = Stream::Reading(TrackerTail::default());
                let lobby = Lobby::parse(&bytes)
                    .map_err(|error| found.push(Err(WatchError::Lobby(error))))
                    .ok();
                found.push(Ok(Input::NewMatch(lobby)));
            }
            Ok(None) => {}
            Err(error) => found.push(Err(WatchError::Read { path, error })),
        }
    }

    fn poll_stream(&mut self, found: &mut Vec<Result<Input, WatchError>>) {
        let Stream::Reading(tail) = &mut self.stream else {
            return;
        };
        let path = self.folders.replay.join(TRACKER);
        let len = match Stamp::of(&path) {
            Ok(Some(stamp)) => stamp.len(),
            Ok(None) => return,
            Err(error) => {
                found.push(Err(WatchError::Read { path, error }));
                return;
            }
        };
        if len < tail.fed() {
            found.push(Err(WatchError::StreamRestarted));
            *tail = TrackerTail::default();
        }
        if len == tail.fed() {
            return;
        }
        let bytes = match read_from(&path, tail.fed()) {
            Ok(bytes) => bytes,
            Err(error) => {
                found.push(Err(WatchError::Read { path, error }));
                return;
            }
        };
        match tail.feed(&bytes) {
            Ok(frames) => found.extend(frames.iter().filter_map(|frame| {
                TrackerEvent::decode(frame)
                    .map_err(WatchError::Event)
                    .map(|event| {
                        let at = frame.game_loop();
                        event.map(|event| Input::Tracker { at, event })
                    })
                    .transpose()
            })),
            Err(error) => {
                found.push(Err(WatchError::Stream(error)));
                self.stream = Stream::Broken;
            }
        }
    }

    fn poll_saves(&mut self, found: &mut Vec<Result<Input, WatchError>>) {
        let Some(newest) = saves::newest(&self.folders.accounts) else {
            return;
        };
        if self.save.as_ref() == Some(&newest) {
            return;
        }
        let (path, _) = self.save.insert(newest);
        let path = path.clone();
        // A save the game is still writing has another stamp once it is done, so it is
        // read again then; a broken one is reported once.
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) => {
                found.push(Err(WatchError::Read { path, error }));
                return;
            }
        };
        let read = Archive::open(bytes)
            .map_err(SaveError::from)
            .and_then(|archive| Ok((RejoinSave::read(&archive)?, Counters::read(&archive))));
        match read {
            Ok((save, Ok(counters))) => found.push(Ok(Input::Save(save.with_counters(counters)))),
            Ok((save, Err(error))) => {
                found.push(Err(WatchError::Counters { path, error }));
                found.push(Ok(Input::Save(save)));
            }
            Err(error) => found.push(Err(WatchError::Save { path, error })),
        }
    }
}

/// The paths in `folder`; none when it cannot be listed.
fn entries(folder: &Path) -> impl Iterator<Item = PathBuf> + use<> {
    fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
}

/// The bytes of a file from `offset` to its end.
fn read_from(path: &Path, offset: u64) -> io::Result<Vec<u8>> {
    let mut file = File::open(path)?;
    file.seek(SeekFrom::Start(offset))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    Ok(bytes)
}
