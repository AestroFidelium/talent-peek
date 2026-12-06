use bolero::check;
use hots_live::lobby::Lobby;

use crate::lobby_support::LobbyScenario;

#[test]
fn the_lobby_lists_its_players_in_slot_order() {
    check!().with_type::<LobbyScenario>().for_each(|scenario| {
        let lobby = Lobby::parse(&scenario.write()).unwrap();
        let read: Vec<_> = lobby
            .players()
            .iter()
            .map(|p| (p.battle_tag().name(), p.battle_tag().number(), p.clan()))
            .collect();
        let written: Vec<_> = scenario
            .players
            .iter()
            .map(|p| (p.name.as_str(), p.number, p.clan.as_deref()))
            .collect();
        assert_eq!(read, written);
    });
}

#[test]
fn a_battle_tag_displays_as_name_hash_number() {
    check!().with_type::<LobbyScenario>().for_each(|scenario| {
        let lobby = Lobby::parse(&scenario.write()).unwrap();
        for (read, written) in lobby.players().iter().zip(&scenario.players) {
            let shown = read.battle_tag().to_string();
            assert_eq!(shown, format!("{}#{}", written.name, written.number));
            assert_eq!(shown.parse(), Ok(read.battle_tag().clone()));
        }
    });
}
