//! The game's folders in a temporary directory, written the way the game writes them.

use std::cell::Cell;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use hots_live::watch::GameFolders;
use tempfile::TempDir;

/// The game's replay and accounts folders, created as the game first writes to them.
pub(crate) struct Folders {
    _dir: TempDir,
    replay: PathBuf,
    accounts: PathBuf,
    /// Seconds of a made-up clock: every write gets a later modification time, so no
    /// two writes look alike however fast they come.
    clock: Cell<u64>,
}

impl Folders {
    pub(crate) fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        Self {
            replay: dir
                .path()
                .join("Temp/Heroes of the Storm/TempWriteReplayP1"),
            accounts: dir.path().join("Documents/Heroes of the Storm/Accounts"),
            _dir: dir,
            clock: Cell::new(1_700_000_000),
        }
    }

    pub(crate) fn game(&self) -> GameFolders {
        GameFolders::new(self.replay.clone(), self.accounts.clone())
    }

    pub(crate) fn lobby(&self) -> PathBuf {
        self.replay.join("replay.server.battlelobby")
    }

    fn stream(&self) -> PathBuf {
        self.replay.join("replay.tracker.events")
    }

    fn touch(&self, path: &Path) {
        self.clock.set(self.clock.get() + 1);
        let time = SystemTime::UNIX_EPOCH + Duration::from_secs(self.clock.get());
        File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_modified(time)
            .unwrap();
    }

    fn write(&self, path: &Path, bytes: &[u8]) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
        self.touch(path);
    }

    pub(crate) fn write_lobby(&self, bytes: &[u8]) {
        self.write(&self.lobby(), bytes);
    }

    /// Replaces the whole tracker stream.
    pub(crate) fn write_stream(&self, bytes: &[u8]) {
        self.write(&self.stream(), bytes);
    }

    pub(crate) fn append_stream(&self, bytes: &[u8]) {
        fs::create_dir_all(&self.replay).unwrap();
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.stream())
            .unwrap();
        file.write_all(bytes).unwrap();
        drop(file);
        self.touch(&self.stream());
    }

    /// Writes `Accounts/<account>/Saves/Rejoin/<name>`; `account` is `<id>/<handle>`.
    pub(crate) fn write_save(&self, account: &str, name: &str, bytes: &[u8]) {
        self.write(
            &self.accounts.join(account).join("Saves/Rejoin").join(name),
            bytes,
        );
    }
}
