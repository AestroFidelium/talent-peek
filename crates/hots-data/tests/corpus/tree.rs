use hots_data::game::Game;
use hots_data::hotkey::{Hotkey, Label, Mark};
use hots_data::layout::Key;
use hots_data::talent::TalentText;

use crate::corpus::{heroes, load};
use crate::plain_support::plain;

fn talent(game: &Game, hero: &str, id: &str) -> TalentText {
    game.talents(&game.hero(hero).unwrap())
        .into_iter()
        .find(|talent| talent.id == id)
        .unwrap_or_else(|| panic!("{hero} has no {id}"))
        .text
        .unwrap()
}

/// Orphea's first tier as the game's talent panel shows it.
#[test]
#[ignore = "reads the extracted game from the corpus"]
fn the_rows_are_the_games() {
    let game = load();
    for (id, short, label, mark) in [
        (
            "OrpheaEnPointe",
            "Extra Shadow Waltz damage at its end",
            Label::Key(Key::Q),
            Mark::Upgrade,
        ),
        (
            "OrpheaGrowingNightmare",
            "Quest: Empower Dread eruption",
            Label::Key(Key::E),
            Mark::Quest,
        ),
        (
            "OrpheaAncestralStrength",
            "Abilities deal more damage to disabled enemies",
            Label::Trait,
            Mark::Upgrade,
        ),
    ] {
        let read = talent(&game, "Orphea", id);
        assert_eq!(
            read.short.map(|short| plain(&short.runs)).as_deref(),
            Some(short)
        );
        assert_eq!(
            read.hotkey,
            Hotkey {
                label,
                mark: Some(mark)
            },
            "{id}"
        );
    }
    // A heroic is the ability the hero-select screen lists.
    let jaws = talent(&game, "Orphea", "OrpheaCrushingJaws");
    assert_eq!(
        jaws.hotkey,
        Hotkey {
            label: Label::Heroic,
            mark: None
        }
    );
    assert_eq!(jaws.ability.as_deref(), Some("OrpheaCrushingJaws"));
}

/// The hotkey frames of Uther's rows as the game's talent panel shows them.
#[test]
#[ignore = "reads the extracted game from the corpus"]
fn uthers_hotkeys_are_the_games() {
    let game = load();
    let uther = game.hero("Uther").unwrap();
    let hotkeys: Vec<(String, &str, Option<Mark>)> = game
        .talents(&uther)
        .into_iter()
        .map(|talent| {
            let text = talent.text.unwrap();
            (text.name, text.hotkey.label.as_str(), text.hotkey.mark)
        })
        .collect();
    for (name, label, mark) in [
        ("Silver Touch", "Q", Some(Mark::Quest)),
        ("Wave of Light", "W", Some(Mark::Quest)),
        ("Hammer of the Lightbringer", "E", Some(Mark::Quest)),
        ("Holy Shock", "Active", None),
        ("Pursuit of Justice", "E", Some(Mark::Upgrade)),
        ("Holy Fire", "Passive", None),
        ("Armor of Faith", "Q", Some(Mark::Upgrade)),
        ("Guardian of Ancient Kings", "Trait", Some(Mark::Upgrade)),
        ("Hand of Protection", "Active", None),
        ("Divine Shield", "Heroic (R)", None),
        ("Divine Storm", "Heroic (R)", None),
        ("Beacon of Light", "Q", Some(Mark::Upgrade)),
        ("Tyr's Deliverance", "W", Some(Mark::Upgrade)),
        ("Benediction", "Active", None),
    ] {
        assert!(
            hotkeys.contains(&(name.to_owned(), label, mark)),
            "{name} is not {label} {mark:?}: {:?}",
            hotkeys.iter().find(|(of, ..)| of == name)
        );
    }
}

/// Every hero's tree has seven tiers with the heroics in one; Chromie learns her talents
/// two levels early, Varian picks his heroic at 4.
#[test]
#[ignore = "reads the extracted game from the corpus"]
fn every_tree_has_its_tiers_and_levels() {
    let game = load();
    let levels = |hero: &str| -> Vec<u8> {
        game.hero(hero)
            .unwrap()
            .tree()
            .iter()
            .map(|tier| tier.level)
            .collect()
    };
    let heroic = |hero: &str| {
        game.hero(hero)
            .unwrap()
            .tree()
            .iter()
            .position(|tier| tier.heroic)
    };
    for hero in heroes(&game) {
        let expected: &[u8] = match hero {
            "Chromie" => &[1, 2, 5, 8, 11, 14, 18],
            _ => &[1, 4, 7, 10, 13, 16, 20],
        };
        assert_eq!(levels(hero), expected, "{hero}");
        let expected = if hero == "Varian" { 1 } else { 3 };
        assert_eq!(heroic(hero), Some(expected), "{hero}");
    }
}
