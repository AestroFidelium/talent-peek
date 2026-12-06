use bolero::{TypeGenerator, check};
use hots_live::lobby::{BattleTag, Lobby, LobbyError};

use crate::lobby_support::LobbyScenario;

#[test]
fn lobby_never_panics_on_arbitrary_bytes() {
    check!().for_each(|bytes: &[u8]| {
        let _ = Lobby::parse(bytes);
    });
}

/// A valid lobby with one byte changed.
#[derive(Debug, TypeGenerator)]
struct Damaged {
    lobby: LobbyScenario,
    at: usize,
    byte: u8,
}

#[test]
fn lobby_never_panics_on_a_damaged_file() {
    check!().with_type::<Damaged>().for_each(|damaged| {
        let mut bytes = damaged.lobby.write();
        let len = bytes.len();
        bytes[damaged.at % len] = damaged.byte;
        let _ = Lobby::parse(&bytes);
    });
}

#[test]
fn a_file_without_players_is_an_error() {
    assert_eq!(
        Lobby::parse(b"T:123#456\0\x05nope!\0"),
        Err(LobbyError::NoPlayers)
    );
    assert_eq!(Lobby::parse(&[]), Err(LobbyError::NoPlayers));
}

#[test]
fn battle_tag_parsing_is_total() {
    check!().for_each(|bytes: &[u8]| {
        if let Ok(text) = std::str::from_utf8(bytes)
            && let Ok(tag) = text.parse::<BattleTag>()
        {
            assert_eq!(tag.to_string(), text, "a tag shows as it was read");
        }
    });
}

#[test]
fn malformed_battle_tags_are_refused() {
    for text in [
        "",
        "#1234",
        "Name",
        "Name#",
        "Name#12a",
        "Na#me#12",
        "Name#99999999999",
    ] {
        assert!(text.parse::<BattleTag>().is_err(), "{text:?}");
    }
}
