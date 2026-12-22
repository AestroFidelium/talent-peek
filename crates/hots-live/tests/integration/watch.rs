use std::os::unix::fs::PermissionsExt;

use bolero::{TypeGenerator, check};
use hots_live::game::Input;
use hots_live::lobby::{Lobby, LobbyError};
use hots_live::save::{Counters, CountersError, RejoinSave};
use hots_live::tracker::{EventError, StreamError};
use hots_live::watch::{WatchError, Watcher};

use crate::folders_support::Folders;
use crate::lobby_support::LobbyScenario;
use crate::mpq_support::{ArchiveScenario, File, Storage};
use crate::save_support::SaveScenario;
use crate::streams_support::{level_up, level_ups};
use crate::tracker_support::{Chunked, TrackerScenario};
use crate::versioned_support::Node;

fn inputs(watcher: &mut Watcher) -> Vec<Input> {
    watcher.poll().into_iter().map(Result::unwrap).collect()
}

fn lobby(scenario: &LobbyScenario) -> Input {
    Input::NewMatch(Some(Lobby::parse(&scenario.write()).unwrap()))
}

fn events(stream: &TrackerScenario) -> Vec<Input> {
    stream
        .expected()
        .into_iter()
        .map(|(at, event)| Input::Tracker { at, event })
        .collect()
}

#[test]
fn nothing_is_reported_before_the_game_writes_anything() {
    let folders = Folders::new();
    let mut watcher = Watcher::new(folders.game());
    assert!(watcher.poll().is_empty());
    assert!(watcher.poll().is_empty());
}

/// A match whose stream the game writes a piece at a time.
#[derive(Debug, TypeGenerator)]
struct GrowingMatch {
    lobby: LobbyScenario,
    stream: Chunked,
}

#[test]
fn a_growing_stream_is_reported_once_in_order() {
    check!().with_type::<GrowingMatch>().for_each(|game| {
        let folders = Folders::new();
        folders.write_lobby(&game.lobby.write());
        let mut watcher = Watcher::new(folders.game());
        assert_eq!(inputs(&mut watcher), [lobby(&game.lobby)]);

        let mut reported = Vec::new();
        for piece in game.stream.pieces() {
            folders.append_stream(&piece);
            reported.extend(inputs(&mut watcher));
        }
        assert_eq!(reported, events(&game.stream.stream));
        assert!(watcher.poll().is_empty());
    });
}

/// Two matches in a row.
#[derive(Debug, TypeGenerator)]
struct NextMatch {
    first_lobby: LobbyScenario,
    first_stream: TrackerScenario,
    next_lobby: LobbyScenario,
    next_stream: TrackerScenario,
}

#[test]
fn a_new_lobby_starts_a_new_match_and_its_stream_from_the_start() {
    check!().with_type::<NextMatch>().for_each(|games| {
        let folders = Folders::new();
        folders.write_lobby(&games.first_lobby.write());
        folders.write_stream(&games.first_stream.encode());
        let mut watcher = Watcher::new(folders.game());
        let mut first = vec![lobby(&games.first_lobby)];
        first.extend(events(&games.first_stream));
        assert_eq!(inputs(&mut watcher), first);

        folders.write_lobby(&games.next_lobby.write());
        folders.write_stream(&games.next_stream.encode());
        let mut next = vec![lobby(&games.next_lobby)];
        next.extend(events(&games.next_stream));
        assert_eq!(inputs(&mut watcher), next);
    });
}

#[test]
fn a_stream_that_shrinks_is_read_again_from_the_start() {
    let folders = Folders::new();
    folders.write_stream(&level_ups(3));
    let mut watcher = Watcher::new(folders.game());
    assert_eq!(
        inputs(&mut watcher),
        [level_up(1), level_up(2), level_up(3)]
    );

    folders.write_stream(&level_ups(1));
    let polled = watcher.poll();
    assert!(
        matches!(polled[0], Err(WatchError::StreamRestarted)),
        "{polled:?}"
    );
    assert!(
        matches!(&polled[1..], [Ok(input)] if *input == level_up(1)),
        "{polled:?}"
    );
}

#[test]
fn a_broken_stream_is_reported_once_and_left_until_the_next_match() {
    let folders = Folders::new();
    let scenario = LobbyScenario {
        players: vec![],
        lead: 0,
    };
    folders.write_stream(&[0x0A, 0x00]);
    let mut watcher = Watcher::new(folders.game());
    let polled = watcher.poll();
    assert!(
        matches!(
            polled[..],
            [Err(WatchError::Stream(StreamError::Malformed(_)))]
        ),
        "{polled:?}"
    );
    folders.append_stream(&level_ups(1));
    assert!(watcher.poll().is_empty());

    folders.write_lobby(&scenario.write());
    folders.write_stream(&level_ups(1));
    let polled = watcher.poll();
    assert!(
        matches!(&polled[..], [Err(WatchError::Lobby(LobbyError::NoPlayers)), Ok(Input::NewMatch(None)), Ok(input)] if *input == level_up(1)),
        "{polled:?}"
    );
}

#[test]
fn an_event_without_its_data_is_reported_and_the_stream_goes_on() {
    let folders = Folders::new();
    let mut stream = Vec::new();
    Node::Choice(0, Box::new(Node::Vint(1))).encode(&mut stream);
    Node::Vint(10).encode(&mut stream);
    Node::Struct(vec![(0, Node::Blob(b"LevelUp".to_vec()))]).encode(&mut stream);
    stream.extend(level_ups(1));
    folders.write_stream(&stream);
    let mut watcher = Watcher::new(folders.game());
    let polled = watcher.poll();
    assert!(
        matches!(&polled[..], [Err(WatchError::Event(EventError::Missing { .. })), Ok(input)] if *input == level_up(2)),
        "{polled:?}"
    );
}

#[test]
fn a_file_that_cannot_be_read_is_reported_and_tried_again() {
    let folders = Folders::new();
    let scenario = LobbyScenario {
        players: vec![],
        lead: 0,
    };
    folders.write_lobby(&scenario.write());
    let lobby = folders.lobby();
    std::fs::set_permissions(&lobby, std::fs::Permissions::from_mode(0o000)).unwrap();
    let mut watcher = Watcher::new(folders.game());
    let polled = watcher.poll();
    assert!(
        matches!(&polled[..], [Err(WatchError::Read { path, .. })] if *path == lobby),
        "{polled:?}"
    );

    std::fs::set_permissions(&lobby, std::fs::Permissions::from_mode(0o644)).unwrap();
    let polled = watcher.poll();
    assert!(
        matches!(
            &polled[..],
            [Err(WatchError::Lobby(_)), Ok(Input::NewMatch(None))]
        ),
        "{polled:?}"
    );
}

/// Saves written one after the other, by two accounts.
#[derive(Debug, TypeGenerator)]
struct Saves {
    first: SaveScenario,
    second: SaveScenario,
    by_another_account: bool,
}

fn accounts(handles: &[&str]) -> Input {
    Input::Accounts(handles.iter().map(|h| h.parse().unwrap()).collect())
}

fn save(scenario: &SaveScenario) -> Input {
    let save = RejoinSave::parse(&scenario.details(), &scenario.scores()).unwrap();
    Input::Save(save.with_counters(Counters::parse(&scenario.pool.encode()).unwrap()))
}

#[test]
fn each_new_save_is_reported_once() {
    check!().with_type::<Saves>().for_each(|saves| {
        let folders = Folders::new();
        folders.write_save(
            "1/2-Hero-1-5",
            "0x1A5167E6.StormSave",
            &saves.first.archive(),
        );
        let mut watcher = Watcher::new(folders.game());
        assert_eq!(
            inputs(&mut watcher),
            [accounts(&["2-Hero-1-5"]), save(&saves.first)]
        );
        assert!(watcher.poll().is_empty());

        if saves.by_another_account {
            folders.write_save(
                "7/1-Hero-1-9",
                "0x1A5167E6.StormSave",
                &saves.second.archive(),
            );
            assert_eq!(
                inputs(&mut watcher),
                [accounts(&["1-Hero-1-9", "2-Hero-1-5"]), save(&saves.second)]
            );
        } else {
            folders.write_save(
                "1/2-Hero-1-5",
                "0x1A5167E6.StormSave",
                &saves.second.archive(),
            );
            assert_eq!(inputs(&mut watcher), [save(&saves.second)]);
        }
        assert!(watcher.poll().is_empty());
    });
}

/// A save whose archive holds these files, stored plainly.
fn archive(files: &[(&str, Vec<u8>)]) -> Vec<u8> {
    ArchiveScenario {
        prefix: Vec::new(),
        files: files
            .iter()
            .map(|(name, contents)| File {
                name: (*name).into(),
                contents: contents.clone(),
                storage: Storage::Bzip2,
            })
            .collect(),
        spare_slots: 2,
    }
    .write()
}

#[test]
fn a_save_whose_counters_do_not_read_gives_its_totals_and_is_reported() {
    check!().with_type::<SaveScenario>().for_each(|scenario| {
        let folders = Folders::new();
        let files = [
            ("save.details", scenario.details()),
            ("save.ioSync22", scenario.scores()),
            ("save.ioSync34", vec![1, 0, 0, 0, 1, 0, 0, 0]),
        ];
        folders.write_save("1/2-Hero-1-5", "0x1.StormSave", &archive(&files));
        let mut watcher = Watcher::new(folders.game());
        let polled = watcher.poll();
        let [Ok(Input::Accounts(_)), Err(error), Ok(Input::Save(save))] = &polled[..] else {
            panic!("{polled:?}");
        };
        assert!(
            matches!(
                error,
                WatchError::Counters {
                    error: CountersError::NoSlot { slot: 0 },
                    ..
                }
            ),
            "{error:?}"
        );
        assert_eq!(save.players(), scenario.expected());
        assert_eq!(save.counters(), None);
    });
}

#[test]
fn a_save_that_does_not_read_is_reported() {
    let folders = Folders::new();
    folders.write_save("1/2-Hero-1-5", "0x1.StormSave", b"not an archive");
    folders.write_save("1/2-Hero-1-5", "notes.txt", b"not a save");
    let mut watcher = Watcher::new(folders.game());
    let polled = watcher.poll();
    assert!(
        matches!(
            &polled[..],
            [Ok(Input::Accounts(_)), Err(WatchError::Save { .. })]
        ),
        "{polled:?}"
    );
    assert!(watcher.poll().is_empty());
}

fn locked(path: &std::path::Path) {
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o000)).unwrap();
}

#[test]
fn a_folder_that_cannot_be_entered_is_reported_and_tried_again() {
    let folders = Folders::new();
    folders.write_lobby(
        &LobbyScenario {
            players: vec![],
            lead: 0,
        }
        .write(),
    );
    folders.write_stream(&level_ups(1));
    let replay = folders.lobby().parent().unwrap().to_owned();
    locked(&replay);
    let mut watcher = Watcher::new(folders.game());
    let polled = watcher.poll();
    std::fs::set_permissions(&replay, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(
        matches!(
            &polled[..],
            [Err(WatchError::Read { .. }), Err(WatchError::Read { .. })]
        ),
        "{polled:?}"
    );
    let polled = watcher.poll();
    assert!(
        matches!(&polled[..], [Err(WatchError::Lobby(_)), Ok(Input::NewMatch(None)), Ok(input)] if *input == level_up(1)),
        "{polled:?}"
    );
}

#[test]
fn a_stream_that_cannot_be_read_is_tried_again() {
    let folders = Folders::new();
    folders.write_stream(&level_ups(1));
    let stream = folders.lobby().with_file_name("replay.tracker.events");
    locked(&stream);
    let mut watcher = Watcher::new(folders.game());
    let polled = watcher.poll();
    assert!(
        matches!(&polled[..], [Err(WatchError::Read { path, .. })] if *path == stream),
        "{polled:?}"
    );

    std::fs::set_permissions(&stream, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(inputs(&mut watcher), [level_up(1)]);
}

#[test]
fn a_save_that_cannot_be_read_is_reported_once() {
    let folders = Folders::new();
    folders.write_save("1/2-Hero-1-5", "0x1.StormSave", b"locked away");
    let accounts = folders.game().accounts().to_owned();
    let save = accounts.join("1/2-Hero-1-5/Saves/Rejoin/0x1.StormSave");
    locked(&save);
    let mut watcher = Watcher::new(folders.game());
    let polled = watcher.poll();
    assert!(
        matches!(&polled[..], [Ok(Input::Accounts(_)), Err(WatchError::Read { path, .. })] if *path == save),
        "{polled:?}"
    );
    assert!(watcher.poll().is_empty());
}

#[test]
fn the_accounts_on_this_machine_are_reported_as_they_change() {
    let folders = Folders::new();
    let root = folders.game().accounts().to_owned();
    let mut watcher = Watcher::new(folders.game());
    std::fs::create_dir_all(root.join("1/2-Hero-1-11700908")).unwrap();
    // Not an account: what else the game or the player keeps there.
    std::fs::create_dir_all(root.join("1/Hotkeys")).unwrap();
    std::fs::write(root.join("1/2-Hero-1-7"), b"a file, not a folder").unwrap();
    std::fs::write(root.join("Variables.txt"), b"").unwrap();
    assert_eq!(inputs(&mut watcher), [accounts(&["2-Hero-1-11700908"])]);
    assert!(watcher.poll().is_empty());

    std::fs::create_dir_all(root.join("3/1-Hero-1-42")).unwrap();
    assert_eq!(
        inputs(&mut watcher),
        [accounts(&["1-Hero-1-42", "2-Hero-1-11700908"])]
    );
    assert!(watcher.poll().is_empty());

    std::fs::remove_dir_all(&root).unwrap();
    assert_eq!(inputs(&mut watcher), [accounts(&[])]);
    assert!(watcher.poll().is_empty());
}

#[test]
fn the_folders_of_a_wine_prefix_are_where_proton_puts_them() {
    use std::path::Path;
    let folders = hots_live::watch::GameFolders::in_prefix(Path::new("/games/hots"));
    let user = Path::new("/games/hots/drive_c/users/steamuser");
    let temp = user.join("AppData/Local/Temp/Heroes of the Storm/TempWriteReplayP1");
    assert_eq!(folders.replay(), temp);
    assert_eq!(
        folders.accounts(),
        user.join("Documents/Heroes of the Storm/Accounts")
    );
}
