//! Whether an ability's button can be pressed: a passive's tooltip shows no key.

use hots_data::data::GameData;
use hots_data::hero::Hero;
use hots_data::layout::Key;

/// The key and passiveness of the one ability of a hero whose command card holds `button`.
fn listed(entry: &str, button: &str) -> (Option<Key>, bool) {
    let mut data = GameData::default();
    data.add_catalog(&format!(
        r#"<Catalog>
          <CHero id="Lone">
            <Unit value="HeroLone"/>
            <HeroAbilArray {entry}>
              <Flags index="ShowInHeroSelect" value="1"/>
              <Flags index="Trait" value="1"/>
            </HeroAbilArray>
          </CHero>
          <CUnit id="HeroLone"><CardLayouts>{button}</CardLayouts></CUnit>
        </Catalog>"#
    ))
    .unwrap();
    let hero = Hero::read(&data, "Lone").unwrap();
    let ability = &hero.abilities()[0];
    (ability.key, ability.passive)
}

#[test]
fn the_command_card_says_whether_a_button_is_passive() {
    assert_eq!(
        listed(
            r#"Button="LoneSight""#,
            r#"<LayoutButtons Face="LoneSight" Type="Passive" Slot="Trait"/>"#
        ),
        (Some(Key::D), true)
    );
    // Even one the hero-select screen gives an ability: Deathwing's Aspect of Death.
    assert_eq!(
        listed(
            r#"Button="LoneSight" Abil="LoneSwitch""#,
            r#"<LayoutButtons Face="LoneSight" Type="Passive" Slot="Trait"/>"#
        ),
        (Some(Key::D), true)
    );
    // And one it gives none can be pressed: Zul'jin's Berserker.
    assert_eq!(
        listed(
            r#"Button="LoneRage""#,
            r#"<LayoutButtons Face="LoneRage" Type="AbilCmd" AbilCmd="LoneRage,Execute" Slot="Trait"/>"#
        ),
        (Some(Key::D), false)
    );
}

#[test]
fn off_the_command_card_an_ability_is_passive_without_an_ability_to_use() {
    assert_eq!(listed(r#"Button="LoneSight""#, ""), (Some(Key::D), true));
    assert_eq!(
        listed(r#"Button="LoneSight" Abil="LoneSwitch""#, ""),
        (Some(Key::D), false)
    );
}
