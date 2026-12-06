//! Finding the newest rejoin save: `Accounts/<id>/<handle>/Saves/Rejoin/*.StormSave`.

use std::fs;
use std::path::{Path, PathBuf};

use super::stamp::Stamp;

/// The newest rejoin save of any account, with its stamp. The scan is best-effort: a
/// folder that cannot be listed holds no saves for it.
pub(super) fn newest(accounts: &Path) -> Option<(PathBuf, Stamp)> {
    entries(accounts)
        .flat_map(|account| entries(&account))
        .flat_map(|handle| entries(&handle.join("Saves/Rejoin")))
        .filter(|path| path.extension().is_some_and(|ext| ext == "StormSave"))
        .filter_map(|path| Some((Stamp::of(&path).ok()??, path)))
        .max_by(|(a, a_path), (b, b_path)| (a.modified(), a_path).cmp(&(b.modified(), b_path)))
        .map(|(stamp, path)| (path, stamp))
}

fn entries(folder: &Path) -> impl Iterator<Item = PathBuf> + use<> {
    fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
}
