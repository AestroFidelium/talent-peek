use hots_live::format::mpq::Archive;
use hots_live::player::PlayerId;
use hots_live::save::RejoinSave;
use hots_live::toon::ToonHandle;
use hots_live::tracker::{TrackerEvent, TrackerTail};

use crate::corpus;
use crate::scoreboard_support::scoreboard;

fn open(path: &std::path::Path) -> Archive {
    Archive::open(std::fs::read(path).unwrap()).unwrap()
}

/// Who the tracker stream seats where: player ids and accounts.
fn seated(tracker: &[u8]) -> Vec<(PlayerId, Option<ToonHandle>)> {
    TrackerTail::default()
        .feed(tracker)
        .unwrap()
        .iter()
        .filter_map(|frame| match TrackerEvent::decode(frame).unwrap()? {
            TrackerEvent::PlayerInit { player, toon, .. } => Some((player, toon)),
            _ => None,
        })
        .collect()
}

fn seats(save: &RejoinSave) -> Vec<(PlayerId, Option<ToonHandle>)> {
    save.players().iter().map(|p| (p.player, p.toon)).collect()
}

/// The save written as the match ended seats the players where the replay does and
/// holds its final scoreboard.
fn check_against_replay(save: &RejoinSave, tracker: &[u8]) {
    let board = scoreboard(tracker);
    assert_eq!(save.players().len(), 10);
    assert_eq!(seats(save), seated(tracker));
    for player in save.players() {
        let slot = usize::from(player.player.get()) - 1;
        let stat = |name: &str| u32::try_from(board[name][slot]).unwrap();
        let s = player.stats;
        assert_eq!(s.hero_damage, stat("HeroDamage"), "{:?}", player.player);
        assert_eq!(s.siege_damage, stat("SiegeDamage"), "{:?}", player.player);
        assert_eq!(s.healing, stat("Healing"), "{:?}", player.player);
        assert_eq!(s.damage_taken, stat("DamageTaken"), "{:?}", player.player);
        assert_eq!(
            s.experience,
            stat("ExperienceContribution"),
            "{:?}",
            player.player
        );
        assert_eq!(s.self_healing, stat("SelfHealing"), "{:?}", player.player);
        let score = [
            player.score.solo_kills,
            player.score.takedowns,
            player.score.deaths,
        ];
        let listed = ["SoloKill", "Takedowns", "Deaths"].map(stat);
        assert_eq!(score.map(u32::from), listed, "{:?}", player.player);
    }
}

#[test]
#[ignore = "needs ./corpus (see CLAUDE.md)"]
fn the_final_save_of_the_capture_matches_its_replay() {
    let capture = corpus::capture();
    let save =
        RejoinSave::read(&open(&capture.join("files/14-04-39_0x1A5167E6.StormSave"))).unwrap();
    let replay = open(&capture.join("2026-12-01 14.04.37 Dragon Shire.StormReplay"));
    check_against_replay(&save, &replay.read_file("replay.tracker.events").unwrap());
}

/// A rejoin folder keeps the last save of the account's last match: when the corpus
/// has that match's replay too, the two agree.
#[test]
#[ignore = "needs ./corpus (see CLAUDE.md)"]
fn each_save_whose_replay_is_in_the_corpus_matches_it() {
    let streams: Vec<Vec<u8>> = corpus::files("replays", "StormReplay")
        .iter()
        .map(|path| open(path).read_file("replay.tracker.events").unwrap())
        .collect();
    let mut paired = 0;
    for path in corpus::files("saves", "StormSave") {
        let save = RejoinSave::read(&open(&path)).unwrap();
        if let Some(stream) = streams.iter().find(|stream| seated(stream) == seats(&save)) {
            check_against_replay(&save, stream);
            paired += 1;
        }
    }
    assert!(paired > 0, "no save of the corpus has its replay in it");
}

#[test]
#[ignore = "needs ./corpus (see CLAUDE.md)"]
fn every_save_seats_ten_players_with_accounts() {
    for path in corpus::files("saves", "StormSave") {
        let save = RejoinSave::read(&open(&path)).unwrap();
        assert_eq!(save.players().len(), 10, "{}", path.display());
        assert!(
            save.players().iter().all(|p| p.toon.is_some()),
            "{}",
            path.display()
        );
    }
}

#[test]
#[ignore = "needs ./corpus (see CLAUDE.md)"]
fn totals_never_go_down_during_the_match() {
    let files = corpus::capture().join("files");
    let save = open(&files.join("14-04-39_0x1A5167E6.StormSave"));
    let details = save.read_file("save.details").unwrap();
    let mut dumps: Vec<_> = std::fs::read_dir(&files)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.to_string_lossy().ends_with("_save.ioSync22"))
        .collect();
    dumps.sort();
    assert_eq!(dumps.len(), 14);
    let mut last = None;
    for dump in dumps {
        let save = RejoinSave::parse(&details, &std::fs::read(&dump).unwrap()).unwrap();
        let totals: Vec<_> = save
            .players()
            .iter()
            .map(|p| {
                [
                    p.stats.hero_damage,
                    p.stats.siege_damage,
                    p.stats.healing,
                    p.stats.damage_taken,
                    p.stats.experience,
                    p.stats.self_healing,
                    p.score.solo_kills.into(),
                    p.score.takedowns.into(),
                    p.score.deaths.into(),
                ]
            })
            .collect();
        if let Some(last) = &last {
            for (before, now) in std::iter::zip(last, &totals) {
                assert!(
                    std::iter::zip(before, now).all(|(b, n)| b <= n),
                    "{}",
                    dump.display()
                );
            }
        }
        last = Some(totals);
    }
}
