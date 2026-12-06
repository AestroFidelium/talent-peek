use hots_live::format::mpq::Archive;
use hots_live::format::versioned::{Reader, Value};
use hots_live::lobby::Lobby;

use crate::corpus;

/// The names `replay.details` gives, in working-set slot order (`[clanǂ]name`).
fn details_names(archive: &Archive) -> Vec<String> {
    let details = archive.read_file("replay.details").unwrap();
    let details = Reader::new(&details).parse().unwrap();
    let mut players: Vec<(i64, String)> = details
        .field(0)
        .and_then(Value::as_array)
        .unwrap()
        .iter()
        .map(|p| {
            let slot = p.field(9).and_then(Value::as_int).unwrap();
            (slot, p.field(0).and_then(Value::as_str).unwrap().to_owned())
        })
        .collect();
    players.sort();
    players.into_iter().map(|(_, name)| name).collect()
}

#[test]
#[ignore = "needs ./corpus (see CLAUDE.md)"]
fn every_replay_lobby_names_the_details_players_in_slot_order() {
    let replays = corpus::files("replays", "StormReplay");
    let capture = corpus::capture().join("2026-12-01 14.04.37 Dragon Shire.StormReplay");
    for path in replays.iter().chain([&capture]) {
        let archive = Archive::open(std::fs::read(path).unwrap()).unwrap();
        let lobby = Lobby::parse(&archive.read_file("replay.server.battlelobby").unwrap()).unwrap();
        let names: Vec<String> = lobby
            .players()
            .iter()
            .map(|p| match p.clan() {
                Some(clan) => format!("{clan}\u{1C2}{}", p.battle_tag().name()),
                None => p.battle_tag().name().to_owned(),
            })
            .collect();
        assert_eq!(names, details_names(&archive), "{}", path.display());
    }
}

#[test]
#[ignore = "needs ./corpus (see CLAUDE.md)"]
fn the_live_lobby_of_the_capture_has_ten_players_one_in_a_clan() {
    let path = corpus::capture().join("files/13-44-00_replay.server.battlelobby");
    let lobby = Lobby::parse(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!(lobby.players().len(), 10);
    let clans = lobby.players().iter().filter_map(|p| p.clan()).count();
    assert_eq!(clans, 1);
}
