use bolero::check;
use hots_live::toon::ToonHandle;

#[test]
fn toon_handle_parsing_is_total_and_shows_what_it_read() {
    check!().for_each(|bytes: &[u8]| {
        if let Ok(text) = std::str::from_utf8(bytes)
            && let Ok(toon) = text.parse::<ToonHandle>()
        {
            assert_eq!(toon.to_string(), text);
        }
    });
}

#[test]
fn malformed_toon_handles_are_refused() {
    for text in [
        "",
        "2-Hero-1",
        "2-Hero-1-11700908-9",
        "2-S2-1-11700908",
        "02-Hero-1-5",
        "2-Hero-1-",
        "2-Hero-1-99999999999",
        "-2-Hero-1-5",
    ] {
        assert!(text.parse::<ToonHandle>().is_err(), "{text:?}");
    }
}
