use bolero::check;
use twitch_ext::id::{ClientId, UserId};

#[test]
fn user_id_parsing_is_total_and_takes_only_digits() {
    check!().for_each(|bytes: &[u8]| {
        let Ok(text) = std::str::from_utf8(bytes) else {
            return;
        };
        let digits = !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
        match text.parse::<UserId>() {
            Ok(id) => assert_eq!(id.as_str(), text),
            Err(_) => assert!(!digits, "{text:?}"),
        }
        assert_eq!(text.parse::<UserId>().is_ok(), digits);
    });
}

#[test]
fn client_id_parsing_is_total_and_takes_only_letters_and_digits() {
    check!().for_each(|bytes: &[u8]| {
        let Ok(text) = std::str::from_utf8(bytes) else {
            return;
        };
        let alphanumeric = !text.is_empty() && text.bytes().all(|b| b.is_ascii_alphanumeric());
        match text.parse::<ClientId>() {
            Ok(id) => assert_eq!(id.as_str(), text),
            Err(_) => assert!(!alphanumeric, "{text:?}"),
        }
        assert_eq!(text.parse::<ClientId>().is_ok(), alphanumeric);
    });
}
