use hots_data::game::Game;
use hots_data::layout::Key;
use hots_data::tooltip::ValueError;

use crate::corpus::{heroes, load};
use crate::plain_support::plain;

/// Every ability of every hero's hero-select screen reads, as the talents do (see
/// `talents.rs` on Blizzard's slips; a statistic of the running match, such as the damage
/// Genji has deflected, shows as `?` by design), and all but a few special ones (picking a
/// Viking, Hogger's Rage) sit on a key.
#[test]
#[ignore = "reads the extracted game from the corpus"]
fn every_ability_of_every_hero_reads() {
    let game = load();
    let heroes = heroes(&game);
    let (mut abilities, mut unread, mut malformed, mut other, mut unkeyed) =
        (0, Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for hero in &heroes {
        let listed = game.abilities(&game.hero(hero).unwrap());
        assert!(!listed.is_empty(), "{hero} lists no abilities");
        for entry in listed {
            abilities += 1;
            let ability = match entry.ability {
                Ok(ability) => ability,
                Err(error) => {
                    unread.push(format!("{hero} {}: {error}", entry.id));
                    continue;
                }
            };
            if ability.key.is_none() {
                unkeyed.push(format!("{hero} {}", ability.id));
            }
            let lines = [&ability.cost, &ability.cooldown];
            for failure in lines
                .into_iter()
                .flatten()
                .chain([&ability.text])
                .flat_map(|text| &text.failures)
            {
                let line = format!("{hero} {}: {failure}", ability.id);
                match failure.error {
                    ValueError::Formula(_) => malformed.push(line),
                    ValueError::Statistic => {}
                    _ => other.push(line),
                }
            }
        }
    }
    assert!(
        unread.is_empty(),
        "{} abilities without text:\n{}",
        unread.len(),
        unread.join("\n")
    );
    assert!(other.is_empty(), "{}", other.join("\n"));
    assert!(
        malformed.len() * 100 <= abilities,
        "{} of {abilities} abilities:\n{}",
        malformed.len(),
        malformed.join("\n")
    );
    assert!(
        unkeyed.len() * 20 <= abilities,
        "{} of {abilities} abilities on no key:\n{}",
        unkeyed.len(),
        unkeyed.join("\n")
    );
}

fn ability(game: &Game, hero: &str, id: &str) -> hots_data::ability::Ability {
    game.abilities(&game.hero(hero).unwrap())
        .into_iter()
        .find(|listed| listed.id == id)
        .unwrap_or_else(|| panic!("{hero} lists no {id}"))
        .ability
        .unwrap()
}

/// What the data says, each a rule of the tooltip's lines.
#[test]
#[ignore = "reads the extracted game from the corpus"]
fn the_lines_are_the_games() {
    let game = load();
    let line =
        |text: &Option<hots_data::tooltip::Rendered>| text.as_ref().map(|text| plain(&text.runs));
    let storm_bolt = ability(&game, "Muradin", "MuradinStormbolt");
    assert_eq!(storm_bolt.key, Some(Key::Q));
    assert_eq!(line(&storm_bolt.cost).as_deref(), Some("Mana: 45"));
    assert_eq!(
        line(&storm_bolt.cooldown).as_deref(),
        Some("Cooldown: 10 seconds")
    );
    // A button only the hero-select screen has, keyed by its ability's command.
    assert_eq!(
        ability(&game, "Tracer", "TracerBlinkHeroSelect").key,
        Some(Key::Q)
    );
    for (hero, id, cost, cooldown) in [
        // Charges that come back one at a time.
        (
            "Abathur",
            "AbathurToxicNest",
            None,
            Some("Charge Cooldown: 10 seconds"),
        ),
        // Health, the button's own text for the cost.
        (
            "Alexstrasza",
            "AlexstraszaGiftOfLife",
            Some("Health: 15%"),
            Some("Cooldown: 7 seconds"),
        ),
        // The button's text is a key; Brew is Chen's.
        (
            "Arthas",
            "ArthasFrozenTempest",
            Some("Mana: 13 per second"),
            Some("Cooldown: 1 second"),
        ),
        (
            "Chen",
            "ChenKegSmash",
            Some("Brew: 40"),
            Some("Cooldown: 5 seconds"),
        ),
        // The button's text is the text itself.
        (
            "Tychus",
            "TychusRunandGun",
            Some("Mana: 50"),
            Some("Cooldown: 10 Seconds"),
        ),
    ] {
        let read = ability(&game, hero, id);
        assert_eq!(line(&read.cost).as_deref(), cost, "{id}");
        assert_eq!(line(&read.cooldown).as_deref(), cooldown, "{id}");
    }
    let deflect = plain(&ability(&game, "Genji", "GenjiDeflect").text.runs);
    assert!(deflect.contains("Total Damage Deflected: ?"), "{deflect:?}");
}
