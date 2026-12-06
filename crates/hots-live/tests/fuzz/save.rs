use bolero::{TypeGenerator, check};
use hots_live::save::{RejoinSave, SaveError};

use hots_live::player::PlayerId;

use crate::save_support::{SaveScenario, Seated, Totals, details, scores};

/// Arbitrary bytes for either file.
#[derive(Debug, TypeGenerator)]
struct Noise {
    details: Vec<u8>,
    scores: Vec<u8>,
}

#[test]
fn a_save_never_panics_on_arbitrary_bytes() {
    check!().with_type::<Noise>().for_each(|noise| {
        let _ = RejoinSave::parse(&noise.details, &noise.scores);
    });
}

/// A valid save with one byte of a file changed.
#[derive(Debug, TypeGenerator)]
struct Damaged {
    save: SaveScenario,
    in_details: bool,
    at: usize,
    byte: u8,
}

#[test]
fn a_save_never_panics_on_damaged_files() {
    check!().with_type::<Damaged>().for_each(|damaged| {
        let (mut details, mut scores) = (damaged.save.details(), damaged.save.scores());
        let file = if damaged.in_details {
            &mut details
        } else {
            &mut scores
        };
        let len = file.len();
        file[damaged.at % len] = damaged.byte;
        let _ = RejoinSave::parse(&details, &scores);
    });
}

/// A save whose score file has one record too few or too many.
#[derive(Debug, TypeGenerator)]
struct Miscounted {
    save: SaveScenario,
    extra: bool,
}

#[test]
fn a_score_file_without_exactly_sixteen_records_is_refused() {
    check!().with_type::<Miscounted>().for_each(|scenario| {
        let scores = scenario.save.scores();
        let anchor = scores
            .windows(4)
            .position(|w| w == [0, 0, 0, 0x0C])
            .unwrap();
        let record = &scores[anchor..anchor + 16];
        let changed = if scenario.extra {
            [scores.as_slice(), record].concat()
        } else {
            [&scores[..anchor], &[0xEE; 16], &scores[anchor + 16..]].concat()
        };
        let found = if scenario.extra { 17 } else { 15 };
        assert_eq!(
            RejoinSave::parse(&scenario.save.details(), &changed).err(),
            Some(SaveError::Records { found })
        );
    });
}

#[test]
fn details_without_players_are_refused() {
    let save = RejoinSave::parse(&[0x05, 0x00], &[]);
    assert!(matches!(save, Err(SaveError::Details)), "{save:?}");
}

/// The last slot's player, whose record the end of the file cuts.
#[derive(Debug, TypeGenerator)]
struct CutShort {
    totals: Totals,
    #[generator(0usize..=199)]
    kept: usize,
}

#[test]
fn a_record_cut_off_by_the_end_of_the_file_is_refused() {
    check!().with_type::<CutShort>().for_each(|cut| {
        let last = PlayerId::new(PlayerId::MAX).unwrap();
        let seated = [Seated {
            player: last,
            toon: None,
            totals: cut.totals,
        }];
        let mut scores = scores(&seated, &[0; 16], 0xC3);
        // The last record's anchor, then `kept` bytes of the 104 + 192 its stats need.
        let anchor = scores.len() - 304;
        scores.truncate(anchor + 16 + cut.kept);
        assert_eq!(
            RejoinSave::parse(&details(&seated, 0), &scores).err(),
            Some(SaveError::ShortRecord { player: last })
        );
    });
}
