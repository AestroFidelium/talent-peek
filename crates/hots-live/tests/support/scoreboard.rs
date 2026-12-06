//! The end-of-match scoreboard of a replay, read straight from its tracker stream, as
//! the reference the save's totals are checked against.

use std::collections::BTreeMap;

use hots_live::format::versioned::{Reader, Value};

/// `SScoreResultEvent`.
const SCORE_RESULT: i64 = 11;

/// Stat name -> the value of every player slot (index = player id - 1).
pub(crate) fn scoreboard(tracker: &[u8]) -> BTreeMap<String, Vec<i64>> {
    let mut reader = Reader::new(tracker);
    let mut board = BTreeMap::new();
    while let (Ok(_delta), Ok(id), Ok(event)) = (reader.parse(), reader.parse(), reader.parse()) {
        if id.as_int() != Some(SCORE_RESULT) {
            continue;
        }
        // { 0: [ { 0: name, 1: [ per slot: [ { 0: value, 1: time } ] ] } ] }
        for column in event.field(0).and_then(Value::as_array).unwrap() {
            let name = column.field(0).and_then(Value::as_str).unwrap().to_owned();
            let values = column
                .field(1)
                .and_then(Value::as_array)
                .unwrap()
                .iter()
                .map(|slot| {
                    slot.as_array()
                        .and_then(|v| v.first())
                        .and_then(|v| v.field(0))
                        .and_then(Value::as_int)
                        .unwrap_or(0)
                })
                .collect();
            board.insert(name, values);
        }
    }
    board
}
