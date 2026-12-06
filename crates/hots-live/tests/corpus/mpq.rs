use hots_live::format::mpq::{Archive, MpqError};

use crate::corpus;

/// The files we need read whole; every other listed file reads too, or is one this
/// reader does not implement (multi-sector), and never comes out corrupt.
fn check_archive(path: &std::path::Path, needed: &[&str]) {
    let archive = Archive::open(std::fs::read(path).unwrap()).unwrap();
    for name in needed {
        if let Err(err) = archive.read_file(name) {
            panic!("{}: {err}", path.display());
        }
    }
    let listfile = archive.read_file("(listfile)").unwrap();
    for name in std::str::from_utf8(&listfile)
        .unwrap()
        .lines()
        .map(str::trim)
    {
        match archive.read_file(name) {
            Ok(_) | Err(MpqError::Unsupported { .. }) => {}
            Err(err) => panic!("{}: {err}", path.display()),
        }
    }
}

#[test]
#[ignore = "needs ./corpus (see CLAUDE.md)"]
fn rejoin_saves_read() {
    for save in corpus::files("saves", "StormSave") {
        check_archive(&save, &["save.details", "save.ioSync22"]);
    }
}

#[test]
#[ignore = "needs ./corpus (see CLAUDE.md)"]
fn replays_read() {
    let needed = [
        "replay.details",
        "replay.server.battlelobby",
        "replay.tracker.events",
    ];
    for replay in corpus::files("replays", "StormReplay") {
        check_archive(&replay, &needed);
    }
}
