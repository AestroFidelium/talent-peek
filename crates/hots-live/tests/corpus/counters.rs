use std::collections::BTreeMap;

use hots_live::format::mpq::Archive;
use hots_live::game::{Game, Input};
use hots_live::player::PlayerId;
use hots_live::save::{Count, Counters, RejoinSave};
use hots_live::tracker::{Frame, GameLoop, TrackerEvent, TrackerTail};

use crate::corpus;

/// The quests that count the regeneration globes gathered since the talent was picked,
/// with the count they stop at.
const GLOBE_QUESTS: [(&str, u32); 8] = [
    ("ETCMasteryProgRock", 1000),
    ("FirebatNewHabits", 15),
    ("JainaFingersOfFrost", 20),
    ("KaelthasManaAddict", 1000),
    ("RagnarosCatchingFire", 15),
    ("StitchesHungryforMore", 1000),
    ("TyraelArdentRestoration", 1000),
    ("ZeratulShadowHunter", 15),
];

/// Every save of the corpus: those of the rejoin folders and the capture's.
fn saves() -> Vec<Archive> {
    let mut paths = corpus::files("saves", "StormSave");
    paths.extend(corpus::files("dragon-shire/files", "StormSave"));
    paths
        .iter()
        .map(|path| Archive::open(std::fs::read(path).unwrap()).unwrap())
        .collect()
}

/// Who gathered a globe in `frame`, if it tells of one.
fn globe(frame: &Frame) -> Option<PlayerId> {
    let event = frame.event();
    if event.field(0)?.as_blob()? != b"RegenGlobePickedUp" {
        return None;
    }
    let id = event.field(2)?.as_array()?.first()?.field(1)?;
    PlayerId::try_from(id.as_int()?).ok()
}

#[test]
#[ignore = "needs ./corpus (see CLAUDE.md)"]
fn a_globe_quest_counts_the_globes_gathered_since_it_was_picked() {
    let mut checked = 0;
    for save in saves() {
        let counters = Counters::read(&save).unwrap();
        let stream = save.read_file("replay.tracker.events").unwrap();
        let mut globes: BTreeMap<(PlayerId, &str), (GameLoop, u32)> = BTreeMap::new();
        for frame in TrackerTail::default().feed(&stream).unwrap() {
            if let Some(TrackerEvent::TalentChosen { player, talent }) =
                TrackerEvent::decode(&frame).unwrap()
                && let Some((quest, _)) = GLOBE_QUESTS.iter().find(|(id, _)| **id == *talent)
            {
                globes.insert((player, quest), (frame.game_loop(), 0));
            }
            if frame.id() == 10
                && let Some(gatherer) = globe(&frame)
            {
                for ((player, _), (_, count)) in &mut globes {
                    *count += u32::from(*player == gatherer);
                }
            }
        }
        for ((player, quest), (picked, count)) in globes {
            let (_, most) = GLOBE_QUESTS.iter().find(|(id, _)| *id == quest).unwrap();
            let added = counters.added(player, picked.after(1));
            let gathered = Count::from_fixed(i32::try_from(count.min(*most)).unwrap() * 4096);
            assert_eq!(added.first(), Some(&(0, gathered)), "{quest}");
            checked += 1;
        }
    }
    assert!(checked >= 5, "only {checked} globe quests in the corpus");
}

/// The match of a save, as far as the save goes.
fn game(save: &Archive) -> Game {
    let mut game = Game::default();
    game.on(Input::NewMatch(None)).unwrap();
    let stream = save.read_file("replay.tracker.events").unwrap();
    for frame in TrackerTail::default().feed(&stream).unwrap() {
        if let Some(event) = TrackerEvent::decode(&frame).unwrap() {
            let at = frame.game_loop();
            game.on(Input::Tracker { at, event }).unwrap();
        }
    }
    let counters = Counters::read(save).unwrap();
    let save = RejoinSave::read(save).unwrap().with_counters(counters);
    game.on(Input::Save(save)).unwrap();
    game
}

/// A talent's counters, and a hero's, are found by the game loop they were added in: a
/// quest has one in nearly every match, and no save has none.
#[test]
#[ignore = "needs ./corpus (see CLAUDE.md)"]
fn every_save_has_counters_that_came_with_talents() {
    for save in saves() {
        let players = game(&save).snapshot().players;
        let groups: Vec<_> = players.iter().flat_map(|p| &p.counters).collect();
        assert!(!groups.is_empty());
        // No talent adds more than five.
        assert!(groups.iter().all(|added| added.counts.len() <= 6));
        // The first is what the types are counted from.
        assert!(groups.iter().all(|added| added.counts[0].0 == 0));
    }
}
