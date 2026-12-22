//! How the real quests count.

use std::collections::BTreeMap;

use hots_data::counting::{Counting, Goal, GoalKind, Source};
use hots_data::game::Game;
use hots_data::hotkey::Mark;

use crate::corpus::{heroes, load};

/// How each talent that is a quest counts, and each hero's quest from the start, by the
/// talent or the hero.
fn all(game: &Game) -> BTreeMap<String, Option<Counting>> {
    let mut all = BTreeMap::new();
    for id in heroes(game) {
        let hero = game.hero(id).unwrap();
        for talent in game.talents(&hero) {
            let text = talent.text.unwrap();
            if text.hotkey.mark == Some(Mark::Quest) {
                all.insert(talent.id, text.counting);
            }
        }
        for listed in game.quests(&hero).unwrap() {
            all.insert(id.to_owned(), listed.quest.unwrap().counting);
        }
    }
    all
}

#[test]
#[ignore = "reads the extracted game from the corpus"]
fn every_quest_counts() {
    let game = load();
    let all = all(&game);
    let silent: Vec<_> = all.iter().filter(|(_, c)| c.is_none()).collect();
    assert!(silent.is_empty(), "{silent:?}");
    assert!(all.len() > 140, "{} quests", all.len());
    // Few talents go by a counter of the hero's: Nazeebo's Vile Infection.
    let borrowed: Vec<_> = all
        .iter()
        .filter(|(id, c)| {
            c.is_some_and(|c| c.place.source == Source::Hero) && game.hero(id).is_err()
        })
        .map(|(id, _)| id.as_str())
        .collect();
    assert_eq!(borrowed, ["WitchDoctorVileInfection"]);
}

#[test]
#[ignore = "reads the extracted game from the corpus"]
fn the_goals_are_those_the_texts_tell() {
    let all = all(&load());
    let of = |kind| move |count| Some(Goal { count, kind });
    let [reached, passed, gambit] = [GoalKind::Final, GoalKind::Passed, GoalKind::Gambit].map(of);
    for (quest, goal) in [
        ("ChenAccumulatingFlame", passed(80.0)),
        ("KaelthasManaAddict", passed(20.0)),
        ("ChromieDragonsBreathDeepBreathing", passed(20.0)),
        ("WitchDoctorVileInfection", passed(175.0)),
        ("Zuljin", passed(30.0)),
        ("Butcher", passed(200.0)),
        ("ChromieSandBlastOnceAgainTheFirstTime", reached(20.0)),
        ("AlexstraszaFlamesOfFuryFlameBuffet", reached(50.0)),
        ("AurielIncreasingClaritySacredSweepTalent", reached(25.0)),
        ("RagnarosEmpowerSulfurasSulfurasHungers", reached(25.0)),
        ("HanzoTargetPractice", reached(5.0)),
        ("MephistoSkullMissileUnyieldingPower", reached(40.0)),
        ("Deathwing", reached(2000.0)),
        ("Jaina", reached(30_000.0)),
        ("Xalatath", reached(100.0)),
        ("CrusaderPassiveDivineFortress", gambit(5.0)),
        ("DehakaDragTalentFeedingFrenzy", gambit(3.0)),
        ("StitchesSecondHelping", gambit(5.0)),
        ("CrusaderMasteryLawsOfHope", None),
        ("DemonHunterMultishotFireAtWill", None),
        ("OrpheaRavenousHunger", None),
        ("StitchesHungryforMore", None),
        ("Alarak", None),
        ("Whitemane", None),
    ] {
        assert_eq!(all[quest].unwrap().goal, goal, "{quest}");
    }
}

/// The places as the rejoin saves show them.
#[test]
#[ignore = "reads the extracted game from the corpus"]
fn the_counters_are_where_the_saves_have_them() {
    let all = all(&load());
    for (quest, offset, rank, of) in [
        ("StitchesHungryforMore", 0, 0, 1),
        ("TyraelArdentRestoration", 0, 0, 2),
        ("GreymaneWizenedDuelist", 4, 1, 2),
        ("HanzoTargetPractice", 5, 2, 3),
        ("VarianHighKingsQuestQuest", 3, 3, 5),
    ] {
        let place = all[quest].unwrap().place;
        assert_eq!(
            (place.offset, place.rank, place.of),
            (offset, rank, of),
            "{quest}"
        );
    }
    // The shared data refers to these two before the heroes' own defines them, last of
    // theirs: far apart in the saves, and first.
    for quest in ["Xalatath", "FalstadHammerangGatheringStorm"] {
        assert_eq!(all[quest].unwrap().place.rank, 0, "{quest}");
    }
}
