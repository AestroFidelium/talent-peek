use bolero::check;
use hots_live::format::versioned::{DecodeError, Problem, Reader};

/// Decodes values one after another until the stream runs out or breaks.
fn read_all(bytes: &[u8]) {
    let mut reader = Reader::new(bytes);
    // Every value takes at least one byte, so this ends.
    for _ in 0..=bytes.len() {
        let before = reader.position();
        if reader.parse().is_err() {
            return;
        }
        assert!(
            reader.position() > before,
            "a value takes at least one byte"
        );
        assert!(reader.position() <= bytes.len());
    }
}

#[test]
fn reader_never_panics_on_arbitrary_bytes() {
    check!().for_each(read_all);
}

fn problem(bytes: &[u8]) -> Option<Problem> {
    match Reader::new(bytes).parse() {
        Err(DecodeError::Malformed { problem, .. }) => Some(problem),
        _ => None,
    }
}

#[test]
fn an_integer_longer_than_64_bits_is_malformed() {
    // Tag 0x09, then eleven bytes that all say "more follows".
    let mut bytes = vec![0x09];
    bytes.extend([0xFF; 11]);
    bytes.push(0x01);
    assert_eq!(problem(&bytes), Some(Problem::IntegerTooLong));
}

#[test]
fn a_count_larger_than_the_stream_is_truncated() {
    // An array claiming 2^62 items, with none to follow: more bytes could still come,
    // and nothing is reserved for them meanwhile.
    let bytes = [0x00, 0xFE, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x7F];
    assert_eq!(Reader::new(&bytes).parse(), Err(DecodeError::Truncated));
}

#[test]
fn a_negative_count_is_malformed() {
    // A blob of length -1 (zig-zag 0x01).
    assert_eq!(problem(&[0x02, 0x01]), Some(Problem::NegativeCount(-1)));
}

#[test]
fn an_unknown_tag_is_malformed_and_says_where() {
    let bytes = [0x06, 0x07, 0x0A];
    let mut reader = Reader::new(&bytes);
    assert_eq!(reader.parse().map(|v| v.as_int()), Ok(Some(7)));
    assert_eq!(
        reader.parse(),
        Err(DecodeError::Malformed {
            at: 2,
            problem: Problem::UnknownTag(0x0A)
        })
    );
}

#[test]
fn values_nested_too_deep_are_malformed() {
    // A present optional inside a present optional inside …, far past any real file.
    let mut bytes = [0x04, 0x01].repeat(1000);
    bytes.extend([0x06, 0x00]);
    assert_eq!(problem(&bytes), Some(Problem::TooDeep));
}
