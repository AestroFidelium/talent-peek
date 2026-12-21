use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::sync::{Arc, Mutex};

use bolero::{TypeGenerator, check};
use hots_live::follow::Follower;
use hots_live::lobby::Lobby;
use hots_live::snapshot::{Phase, Snapshot};

use crate::folders_support::Folders;
use crate::lobby_support::LobbyScenario;
use crate::save_support::SaveScenario;
use crate::streams_support::{level_ups, seated};

#[test]
fn the_first_poll_publishes_and_an_unchanged_match_is_not_published_again() {
    let folders = Folders::new();
    let mut follower = Follower::new(folders.game());
    assert_eq!(follower.poll(), Some(&Snapshot::default()));
    assert_eq!(follower.poll(), None);
}

/// Saves left over from earlier matches, found before any match loads.
#[derive(Debug, TypeGenerator)]
struct LeftOver {
    first: SaveScenario,
    second: SaveScenario,
}

#[test]
fn a_save_of_another_match_changes_nothing() {
    check!().with_type::<LeftOver>().for_each(|saves| {
        let folders = Folders::new();
        folders.write_save("1/2-Hero-1-5", "0x1.StormSave", &saves.first.archive());
        let mut follower = Follower::new(folders.game());
        assert_eq!(follower.poll(), Some(&Snapshot::default()));
        folders.write_save("1/2-Hero-1-5", "0x1.StormSave", &saves.second.archive());
        assert_eq!(follower.poll(), None);
    });
}

#[test]
fn a_loading_match_is_published_with_its_names() {
    check!().with_type::<LobbyScenario>().for_each(|lobby| {
        let folders = Folders::new();
        let mut follower = Follower::new(folders.game());
        follower.poll();
        folders.write_lobby(&lobby.write());
        let names: Vec<_> = Lobby::parse(&lobby.write())
            .unwrap()
            .players()
            .iter()
            .map(|p| Some(p.battle_tag().name().into()))
            .collect();
        let snapshot = follower.poll().unwrap();
        assert_eq!(snapshot.phase, Phase::Loading);
        assert_eq!(
            snapshot
                .players
                .iter()
                .map(|p| p.name.clone())
                .collect::<Vec<_>>(),
            names
        );
    });
}

#[test]
fn the_player_whose_account_is_on_this_machine_is_the_streamer() {
    let folders = Folders::new();
    let accounts = folders.game().accounts().to_owned();
    std::fs::create_dir_all(accounts.join("1/2-Hero-1-11700908")).unwrap();
    let mut follower = Follower::new(folders.game());
    folders.write_lobby(
        &LobbyScenario {
            players: vec![],
            lead: 0,
        }
        .write(),
    );
    folders.write_stream(&seated([5, 11_700_908]));
    let snapshot = follower.poll().unwrap();
    assert_eq!(snapshot.phase, Phase::Playing);
    assert_eq!(snapshot.streamer, Some(1));
}

#[test]
fn a_match_without_an_account_of_this_machine_has_no_streamer() {
    let folders = Folders::new();
    let accounts = folders.game().accounts().to_owned();
    std::fs::create_dir_all(accounts.join("1/2-Hero-1-11700908")).unwrap();
    let mut follower = Follower::new(folders.game());
    folders.write_lobby(
        &LobbyScenario {
            players: vec![],
            lead: 0,
        }
        .write(),
    );
    folders.write_stream(&seated([5, 6]));
    let snapshot = follower.poll().unwrap();
    assert_eq!(snapshot.phase, Phase::Playing);
    assert_eq!(snapshot.streamer, None);
}

/// What is logged while `run` runs, as text, from debug on.
fn logged(run: impl FnOnce()) -> String {
    #[derive(Clone, Default)]
    struct Log(Arc<Mutex<Vec<u8>>>);
    impl Write for Log {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let log = Log::default();
    let writer = log.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || writer.clone())
        .with_ansi(false)
        .with_max_level(tracing::Level::DEBUG)
        .finish();
    tracing::subscriber::with_default(subscriber, run);
    String::from_utf8(log.0.lock().unwrap().clone()).unwrap()
}

#[test]
fn files_that_do_not_read_are_logged_with_their_causes() {
    let folders = Folders::new();
    folders.write_lobby(b"");
    std::fs::set_permissions(folders.lobby(), std::fs::Permissions::from_mode(0o000)).unwrap();
    let mut follower = Follower::new(folders.game());
    let log = logged(|| {
        follower.poll();
    });
    assert!(log.contains("WARN"), "{log}");
    assert!(log.contains("cannot read the game's files"), "{log}");
    assert!(log.contains("battlelobby: Permission denied"), "{log}");
}

#[test]
fn inputs_that_do_not_fit_the_match_are_logged() {
    let folders = Folders::new();
    folders.write_stream(&level_ups(1));
    let mut follower = Follower::new(folders.game());
    let log = logged(|| {
        follower.poll();
    });
    assert!(log.contains("WARN"), "{log}");
    assert!(log.contains("no match is loading"), "{log}");
}

#[test]
fn a_save_of_another_match_is_logged_for_debugging_only() {
    check!().with_type::<SaveScenario>().for_each(|save| {
        let folders = Folders::new();
        folders.write_save("1/2-Hero-1-5", "0x1.StormSave", &save.archive());
        let mut follower = Follower::new(folders.game());
        let log = logged(|| {
            follower.poll();
        });
        assert!(log.contains("DEBUG"), "{log}");
        assert!(
            log.contains("ignored a rejoin save of another match"),
            "{log}"
        );
        assert!(!log.contains("WARN"), "{log}");
    });
}
