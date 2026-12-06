use bolero::{TypeGenerator, check};
use hots_live::format::mpq::{Archive, MpqError};

use crate::mpq_support::{ArchiveScenario, File, Storage};

fn read_everything(bytes: Vec<u8>, names: &[&str]) {
    if let Ok(archive) = Archive::open(bytes) {
        for name in names {
            let _ = archive.read_file(name);
        }
    }
}

#[test]
fn archive_never_panics_on_arbitrary_bytes() {
    check!().for_each(|bytes: &[u8]| {
        let mut data = b"MPQ\x1a".to_vec();
        data.extend_from_slice(bytes);
        read_everything(data, &["save.ioSync0", "(listfile)"]);
    });
}

/// A valid archive with one byte changed.
#[derive(Debug, TypeGenerator)]
struct Damaged {
    archive: ArchiveScenario,
    at: usize,
    byte: u8,
}

#[test]
fn archive_never_panics_on_a_damaged_archive() {
    check!().with_type::<Damaged>().for_each(|damaged| {
        let mut bytes = damaged.archive.write();
        let len = bytes.len();
        bytes[damaged.at % len] = damaged.byte;
        let names: Vec<&str> = damaged
            .archive
            .files
            .iter()
            .map(|f| f.name.as_str())
            .collect();
        read_everything(bytes, &names);
    });
}

#[test]
fn bytes_without_the_magic_are_no_archive() {
    assert_eq!(
        Archive::open(b"MPQ\x1b not quite".to_vec()).err(),
        Some(MpqError::NoHeader)
    );
}

#[test]
fn a_header_cut_short_is_truncated() {
    let read = Archive::open(b"prefixMPQ\x1a\x20\x00".to_vec());
    assert!(matches!(read, Err(MpqError::Truncated(_))), "{read:?}");
}

#[test]
fn an_archive_without_a_hash_table_is_refused() {
    let mut header = b"MPQ\x1a".to_vec();
    header.extend([0; 28]);
    assert_eq!(Archive::open(header).err(), Some(MpqError::EmptyHashTable));
}

/// An archive of one file that bzip2 shrinks.
fn one_file(storage: Storage) -> ArchiveScenario {
    ArchiveScenario {
        prefix: Vec::new(),
        files: vec![File {
            name: "save.details".into(),
            contents: vec![7; 1000],
            storage,
        }],
        spare_slots: 1,
    }
}

#[test]
fn a_file_packed_another_way_is_unsupported() {
    let unsupported = |flags, method| {
        Err(MpqError::Unsupported {
            name: "save.details".into(),
            flags,
            method,
        })
    };
    // Split into sectors (as the replays' big files are), or encrypted.
    for flags in [0x8000_0200, 0x8101_0000] {
        let archive = Archive::open(one_file(Storage::Plain).write_flagged(flags)).unwrap();
        assert_eq!(archive.read_file("save.details"), unsupported(flags, 0));
    }
    // Compressed by another method than bzip2: the byte in front of the data.
    let mut bytes = one_file(Storage::Bzip2).write();
    bytes[32] = 0x02;
    let archive = Archive::open(bytes).unwrap();
    assert_eq!(
        archive.read_file("save.details"),
        unsupported(0x8100_0200, 2)
    );
}
