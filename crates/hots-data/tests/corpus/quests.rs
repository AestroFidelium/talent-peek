//! The quests heroes have from the start, as the quest column of the game's scoreboard
//! lists them.

use hots_data::tooltip::ValueError;

use crate::corpus::{heroes, load};
use crate::plain_support::plain;

#[test]
#[ignore = "reads the extracted game from the corpus"]
fn the_quests_are_the_scoreboards() {
    let game = load();
    let quests = |id| {
        game.quests(&game.hero(id).unwrap())
            .unwrap()
            .into_iter()
            .map(|listed| listed.quest.unwrap())
            .collect::<Vec<_>>()
    };
    for (hero, name, icon, says) in [
        // Named by what counts it: not Berserker, the ability whose text tells of it.
        (
            "Zuljin",
            "You Want Axe?",
            "storm_ui_icon_talent_seasonedmarksman",
            "[quest]Quest: Every ",
        ),
        // Rewards by level alone.
        (
            "Stitches",
            "Extended Hook",
            "storm_ui_icon_stitches_hook",
            "Hook gains an additional ",
        ),
        (
            "Maiev",
            "Vigorous Vaulter",
            "storm_ui_icon_maiev_trait",
            "Vault of the Wardens gains an additional charge at Level 20",
        ),
        (
            "Jaina",
            "Frostbite",
            "storm_ui_icon_jaina_frostbite",
            "Jaina's Abilities Chill targets",
        ),
        (
            "Muradin",
            "It's Hammer Time!",
            "storm_ui_icon_muradin_stormbolt",
            "[quest]Quest: Basic Attack enemies affected by Stuns",
        ),
    ] {
        let [quest] = &quests(hero)[..] else {
            panic!("{hero}: {:?}", quests(hero));
        };
        assert_eq!(quest.name, name);
        assert_eq!(quest.icon.as_deref(), Some(icon), "{hero}");
        let text = plain(&quest.text.runs);
        assert!(text.starts_with(says), "{hero}: {text:?}");
    }
    // A heroic's quest is the talent's, and Uther has none of his own.
    for hero in ["Ragnaros", "Malthael", "Leoric", "Uther"] {
        assert_eq!(quests(hero), [], "{hero}");
    }
}

/// Every quest reads whole and fits the column's two places.
#[test]
#[ignore = "reads the extracted game from the corpus"]
fn every_quest_of_every_hero_reads() {
    let game = load();
    let (mut found, mut malformed) = (0, 0);
    for id in heroes(&game) {
        let quests = game.quests(&game.hero(id).unwrap()).unwrap();
        assert!(quests.len() <= 2, "{id}: {quests:?}");
        for listed in quests {
            let quest = listed.quest.unwrap_or_else(|error| panic!("{id}: {error}"));
            for failure in quest.text.failures {
                // Kerrigan's Ravage: a slip of Blizzard's (see `talents.rs`).
                assert!(
                    matches!(failure.error, ValueError::Formula(_)),
                    "{id}: {failure}"
                );
                malformed += 1;
            }
            assert!(quest.icon.is_some(), "{id}");
            found += 1;
        }
    }
    assert!(found > 20, "{found} quests");
    assert!(malformed <= 2, "{malformed} numbers");
}
