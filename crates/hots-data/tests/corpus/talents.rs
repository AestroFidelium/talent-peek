use hots_data::tooltip::ValueError;

use crate::corpus::{heroes, load};
use crate::plain_support::plain;

/// Blizzard now and then ships a slip in a formula and fixes it some patches later; the
/// game reads past the ones seen so far (`100(…)`, `*-`, `--`, a trailing `,`), and so do
/// we. A formula even the game could not mean shows as `?`. A failure of any other kind,
/// or more than a handful, is a rule of ours gone wrong.
#[test]
#[ignore = "reads the extracted game from the corpus"]
fn every_talent_of_every_hero_reads() {
    let game = load();
    let heroes = heroes(&game);
    assert!(heroes.len() > 80, "{} heroes", heroes.len());
    let (mut talents, mut unread, mut malformed, mut other) =
        (0, Vec::new(), Vec::new(), Vec::new());
    for hero in &heroes {
        for talent in game.talents(&game.hero(hero).unwrap()) {
            talents += 1;
            let text = match talent.text {
                Ok(text) => text,
                Err(error) => {
                    unread.push(format!("{}: {error}", talent.id));
                    continue;
                }
            };
            for failure in text.text.failures {
                let line = format!("{}: {failure}", talent.id);
                match failure.error {
                    ValueError::Formula(_) => malformed.push(line),
                    _ => other.push(line),
                }
            }
        }
    }
    assert!(
        unread.is_empty(),
        "{} talents without text:\n{}",
        unread.len(),
        unread.join("\n")
    );
    assert!(other.is_empty(), "{}", other.join("\n"));
    assert!(
        malformed.len() * 100 <= talents,
        "{} of {talents} talents:\n{}",
        malformed.len(),
        malformed.join("\n")
    );
}

#[test]
#[ignore = "reads the extracted game from the corpus"]
fn the_numbers_are_the_games() {
    let game = load();
    for (hero, talent, says) in [
        // A nested value rounds before it is used: 3.875 s × 5 bolts a second.
        (
            "Gall",
            "GallHeroicAbilityShadowboltVolley",
            "unleash 20 Shadow Bolts over 4 seconds, each dealing 87 (+4% per level) damage",
        ),
        // Left to right: `1+Modifier*100` is (1 + 4) × 100.
        (
            "Muradin",
            "MuradinMasteryStormhammerSledgehammer",
            "Storm Bolt deals 500% damage to non-Heroic enemies.",
        ),
        (
            "Tracer",
            "TracerStickyBomb",
            "Increases Pulse Bomb's radius by 50%",
        ),
        (
            "Orphea",
            "OrpheaGrowingNightmare",
            "Increase Dread's damage by 50%. \n\nQuest: Hit 3 enemy Heroes",
        ),
        (
            "LiLi",
            "LiLiHeroicAbilityWaterDragon",
            "dealing 300 (+4% per level) damage and slowing their Movement Speed by 70% for 4 seconds",
        ),
        // 16 periods of 0.5 seconds.
        (
            "Malfurion",
            "MalfurionHeroicAbilityTranquility",
            "80 (+4% per level) Health per second for 8 seconds",
        ),
        // A ratio of two growing damages does not grow; the tooltip writes the last `0%` itself.
        (
            "Zarya",
            "ZaryaWeaponFeelTheHeat",
            "deals 50% additional damage",
        ),
        (
            "Kaelthas",
            "KaelthasFlamestrikeConvection",
            "[quest]Repeatable Quest: Hit 20 enemy Heroes",
        ),
        // A `)` that closes nothing is read past.
        (
            "Lucio",
            "LucioCrossfadeMixingFire",
            "Reduce the cost and cooldown of High Five by 30%.",
        ),
        // Of two operators the last counts: `(1-X)*-1` with X = -60 is 61 - 1.
        (
            "Anduin",
            "AnduinHolyWordSalvationLightOfStormwind",
            "reduces its cooldown by 60 seconds.",
        ),
    ] {
        let talents = game.talents(&game.hero(hero).unwrap());
        let text = talents
            .iter()
            .find(|t| t.id == talent)
            .unwrap()
            .text
            .as_ref()
            .unwrap();
        let shown = plain(&text.text.runs);
        assert!(shown.contains(says), "{talent}: {shown:?}");
    }
}
