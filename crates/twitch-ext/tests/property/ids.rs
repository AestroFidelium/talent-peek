use bolero::check;
use twitch_ext::id::{ClientId, UserId};

use crate::ids_support::{ClientText, UserNumber};

#[test]
fn a_user_id_reads_and_shows_as_written() {
    check!().with_type::<UserNumber>().for_each(|number| {
        let id: UserId = number.text().parse().unwrap();
        assert_eq!(id.as_str(), number.text());
        assert_eq!(id.to_string(), number.text());
    });
}

#[test]
fn a_client_id_reads_and_shows_as_written() {
    check!().with_type::<ClientText>().for_each(|client| {
        let id: ClientId = client.text().parse().unwrap();
        assert_eq!(id.as_str(), client.text());
        assert_eq!(id.to_string(), client.text());
    });
}

#[test]
fn malformed_ids_are_refused() {
    for text in ["", " 123", "123 ", "12a3", "-1", "+1", "１２３", "1_000"] {
        assert!(text.parse::<UserId>().is_err(), "{text:?}");
    }
    for text in ["", " abc", "abc ", "ab-c", "ab_c", "ab\"c", "ab\nc", "äbc"] {
        assert!(text.parse::<ClientId>().is_err(), "{text:?}");
    }
}
