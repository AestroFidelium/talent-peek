use hots_live::format::versioned::Reader;

use crate::corpus;

#[test]
#[ignore = "needs ./corpus (see CLAUDE.md)"]
fn the_final_tracker_stream_decodes_to_its_last_byte() {
    let path = corpus::capture().join("files/14-04-38_replay.tracker.events");
    let bytes = std::fs::read(path).unwrap();
    let mut reader = Reader::new(&bytes);
    let mut values = 0;
    while reader.position() < bytes.len() {
        reader.parse().unwrap();
        values += 1;
    }
    // Delta, id and event: three values per event.
    assert_eq!(values % 3, 0);
    assert!(values / 3 > 8000, "{} events", values / 3);
}
