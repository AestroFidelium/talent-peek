use bolero::check;
use hots_data::path::FieldPath;

#[test]
fn path_parsing_is_total_and_shows_what_it_read() {
    check!().for_each(|bytes: &[u8]| {
        if let Ok(text) = std::str::from_utf8(bytes)
            && let Ok(path) = text.parse::<FieldPath>()
        {
            assert_eq!(path.to_string(), text);
        }
    });
}

#[test]
fn malformed_paths_are_refused() {
    for text in [
        "", ".", "A.", ".A", "A..B", "A[", "A[]", "A[b", "A[b]c", "A[b][c]", "A b", "A]", "[0]",
        "A-B",
    ] {
        assert!(text.parse::<FieldPath>().is_err(), "{text:?}");
    }
}
