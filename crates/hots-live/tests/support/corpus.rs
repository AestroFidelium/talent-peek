//! The local corpus of real game files (`./corpus`, git-ignored: other players' names and
//! account ids). Tests that read it are `#[ignore]`d; `tools/gate all` runs them when the
//! corpus is there. CLAUDE.md says what goes where.

use std::path::{Path, PathBuf};

/// The corpus root: `$TALENT_PEEK_CORPUS`, else `corpus/` at the repository root.
pub(crate) fn root() -> PathBuf {
    std::env::var_os("TALENT_PEEK_CORPUS").map_or_else(
        || Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus"),
        PathBuf::from,
    )
}

/// The files in `folder` of the corpus with extension `extension`, sorted; panics when
/// there are none, so a missing corpus fails loudly instead of passing empty.
pub(crate) fn files(folder: &str, extension: &str) -> Vec<PathBuf> {
    let dir = root().join(folder);
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap_or_else(|err| panic!("{}: {err}", dir.display()))
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == extension))
        .collect();
    files.sort();
    assert!(
        !files.is_empty(),
        "no .{extension} files in {}",
        dir.display()
    );
    files
}

/// The recorded match: live snapshots, copies of closed files and the final replay.
pub(crate) fn capture() -> PathBuf {
    root().join("dragon-shire")
}
