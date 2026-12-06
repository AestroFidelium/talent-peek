use bolero::{TypeGenerator, check};
use hots_live::format::mpq::{Archive, MpqError};

use crate::mpq_support::ArchiveScenario;

#[test]
fn every_file_reads_back_as_written() {
    check!()
        .with_type::<ArchiveScenario>()
        .for_each(|scenario| {
            let archive = Archive::open(scenario.write()).unwrap();
            for file in &scenario.files {
                assert_eq!(
                    archive.read_file(&file.name).unwrap(),
                    file.contents,
                    "{}",
                    file.name
                );
            }
        });
}

#[test]
fn names_are_matched_without_regard_to_case() {
    check!()
        .with_type::<ArchiveScenario>()
        .for_each(|scenario| {
            let archive = Archive::open(scenario.write()).unwrap();
            for file in &scenario.files {
                let shouted = file.name.to_ascii_uppercase();
                assert_eq!(archive.read_file(&shouted).unwrap(), file.contents);
            }
        });
}

/// An archive and a name it may or may not hold.
#[derive(Debug, TypeGenerator)]
struct Lookup {
    archive: ArchiveScenario,
    #[generator(0usize..12)]
    index: usize,
}

#[test]
fn a_file_the_archive_lacks_is_not_found() {
    check!()
        .with_type::<Lookup>()
        .for_each(|Lookup { archive, index }| {
            let name = format!("missing{index}");
            let read = Archive::open(archive.write()).unwrap().read_file(&name);
            assert_eq!(read, Err(MpqError::NotFound(name.into())));
        });
}
