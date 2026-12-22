//! What the game's tooltips showed in Try mode, 2026-12-22: Uther, at levels 1 and 2.

use hots_data::ability::Ability;
use hots_data::game::Game;
use hots_data::number::Precision;
use hots_data::tooltip::Growing;

use crate::corpus::{heroes, load, plain_at};

fn ability(game: &Game, hero: &str, id: &str) -> Ability {
    game.abilities(&game.hero(hero).unwrap())
        .into_iter()
        .find(|listed| listed.id == id)
        .unwrap_or_else(|| panic!("{hero} lists no {id}"))
        .ability
        .unwrap()
}

#[test]
#[ignore = "reads the extracted game from the corpus"]
fn the_numbers_at_a_level_are_the_games() {
    let game = load();
    let light = ability(&game, "Uther", "UtherHolyLight");
    assert_eq!(
        plain_at(1, &light.text.runs),
        "Heal target allied Hero for 376 Health. When used on a target other than Uther, \
         also heal Uther for 188 Health."
    );
    let radiance = ability(&game, "Uther", "UtherHolyRadiance");
    for (level, heal, damage) in [(1, 202, 184), (2, 210, 191)] {
        assert_eq!(
            plain_at(level, &radiance.text.runs),
            format!(
                "Heal all allied Heroes and Minions in a line for {heal} Health, dealing \
                 {damage} damage to enemies."
            )
        );
    }
}

/// The health bar beside those tooltips: at level 6 a growth of exactly 4 % would make 2499.
#[test]
#[ignore = "reads the extracted game from the corpus"]
fn the_growth_is_a_fixed_point_number() {
    let game = load();
    let life = "Unit,HeroUther,LifeMax".parse().unwrap();
    let number = Growing {
        value: game.data.number(&life).unwrap(),
        per_level: game
            .hero("Uther")
            .unwrap()
            .scaling()
            .per_level(&life)
            .unwrap(),
        precision: Precision::default(),
    };
    for (level, health) in [(3, "2222"), (6, "2500")] {
        assert_eq!(
            number.precision.format(number.at(level)).as_deref(),
            Some(health)
        );
    }
}

#[test]
#[ignore = "reads the extracted game from the corpus"]
fn an_ability_appends_its_talents() {
    let game = load();
    let radiance = ability(&game, "Uther", "UtherHolyRadiance");
    let first = &radiance.appended[0];
    assert_eq!(first.talents, ["UtherMasteryWaveofLightHolyRadiance"]);
    assert!(!radiance.passive);
    // Twin Spheres brings Burned Flesh's text too.
    assert!(
        ability(&game, "Kaelthas", "KaelthasFlamestrike")
            .appended
            .iter()
            .any(|text| text.talents == ["KaelthasFlamestrikeBurnedFlesh", "KaelthasTwinSpheres"])
    );
    // Blink's button on the command card is not the hero-select screen's.
    assert!(
        !ability(&game, "Tracer", "TracerBlinkHeroSelect")
            .appended
            .is_empty()
    );
}

/// Most talents change an ability, and its tooltip says so.
#[test]
#[ignore = "reads the extracted game from the corpus"]
fn most_talents_are_appended_to_an_ability() {
    let game = load();
    let (mut talents, mut appended) = (0, 0);
    for id in heroes(&game) {
        let hero = game.hero(id).unwrap();
        talents += hero.talents().count();
        let mut brought: Vec<String> = game
            .abilities(&hero)
            .into_iter()
            .flat_map(|listed| listed.ability.unwrap().appended)
            .flat_map(|text| text.talents)
            .collect();
        brought.sort_unstable();
        brought.dedup();
        assert!(brought.iter().all(|id| hero.talents().any(|own| own == id)));
        appended += brought.len();
    }
    assert!(appended * 10 > talents * 6, "{appended} of {talents}");
}
