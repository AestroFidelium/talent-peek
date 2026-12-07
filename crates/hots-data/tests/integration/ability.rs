use hots_data::ability::Ability;
use hots_data::button::TextError;
use hots_data::data::{GameData, LookupError};
use hots_data::hero::{Hero, HeroAbility};
use hots_data::layout::Key;
use hots_data::strings::GameStrings;
use hots_data::tooltip::{Rendered, Run};

use crate::game_support::{data, palette, strings};

fn plain(rendered: &Rendered) -> String {
    rendered
        .runs
        .iter()
        .map(|run| match run {
            Run::Text { text, .. } => text.as_str(),
            Run::QuestIcon => "[quest]",
        })
        .collect()
}

fn listed<'a>(hero: &'a Hero, button: &str) -> &'a HeroAbility {
    hero.abilities()
        .iter()
        .find(|ability| ability.button == button)
        .unwrap()
}

#[test]
fn a_hero_lists_the_abilities_its_hero_select_screen_shows_with_their_keys() {
    let hero = Hero::read(&data(), "Seer").unwrap();
    let listed: Vec<_> = hero
        .abilities()
        .iter()
        .map(|ability| {
            (
                ability.button.as_str(),
                ability.abil.as_deref(),
                ability.key,
            )
        })
        .collect();
    assert_eq!(
        listed,
        [
            // Its button on the hero's command card.
            ("SeerBolt", Some("SeerBolt"), Some(Key::Q)),
            // A button only the hero-select screen has: its ability's command.
            ("SeerBlinkHeroSelect", Some("SeerBlink"), Some(Key::W)),
            ("SeerLeap", Some("SeerLeap"), Some(Key::E)),
            // On the card twice: the key, not the cancel.
            ("SeerNova", Some("SeerNova"), Some(Key::R)),
            // Off the card: its flags.
            ("SeerWarp", Some("SeerWarp"), Some(Key::R)),
            ("SeerSight", None, Some(Key::D)),
            ("SeerGlideShop", Some("SeerGlide"), Some(Key::Z)),
            ("SeerRage", Some("SeerRage"), None),
        ]
    );
}

#[test]
fn an_ability_reads_its_name_description_cost_cooldown_and_icon() {
    let (data, strings, palette) = (data(), strings(), palette());
    let hero = Hero::read(&data, "Seer").unwrap();
    let bolt = Ability::read(&data, &strings, &palette, &hero, listed(&hero, "SeerBolt")).unwrap();
    assert_eq!(bolt.id, "SeerBolt");
    assert_eq!(bolt.key, Some(Key::Q));
    assert_eq!(bolt.name, "Dread Bolt");
    assert_eq!(plain(&bolt.text), "Deals 85 (+4% per level) damage.");
    assert_eq!(
        bolt.cost.map(|cost| cost.runs),
        Some(vec![Run::Text {
            text: "Mana: 45".to_owned(),
            color: palette.style("StandardTooltipDetails"),
        }])
    );
    assert_eq!(
        bolt.cooldown.as_ref().map(plain).as_deref(),
        Some("Cooldown: 10 seconds")
    );
    // The texture's name, whatever the path and case the data writes it in.
    assert_eq!(bolt.icon.as_deref(), Some("storm_ui_icon_seer_bolt"));
    let blink = Ability::read(
        &data,
        &strings,
        &palette,
        &hero,
        listed(&hero, "SeerBlinkHeroSelect"),
    )
    .unwrap();
    assert_eq!(blink.icon.as_deref(), Some("storm_ui_icon_seer_blink"));
    assert_eq!(plain(&blink.text), "Stores up to 3 charges.");
}

#[test]
fn the_cost_and_cooldown_lines_are_the_games() {
    let (data, strings, palette) = (data(), strings(), palette());
    let hero = Hero::read(&data, "Seer").unwrap();
    for (button, cost, cooldown) in [
        ("SeerBolt", Some("Mana: 45"), Some("Cooldown: 10 seconds")),
        // Charges that come back one at a time; the cooldown between two uses is not shown.
        (
            "SeerBlinkHeroSelect",
            None,
            Some("Charge Cooldown: 9 seconds"),
        ),
        // A single charge is a plain cooldown; an empty vital name hides the cost.
        ("SeerLeap", None, Some("Cooldown: 70 seconds")),
        // The button's own texts; the numbers in them are the parent ability's.
        (
            "SeerNova",
            Some("Mana: 10 per second"),
            Some("Cooldown: 80 seconds"),
        ),
        ("SeerWarp", None, Some("Cooldown: 1 second")),
        // A trait without an ability.
        ("SeerSight", None, None),
        // A cooldown the button does not show.
        ("SeerGlideShop", None, None),
        // A vital it does not spend.
        ("SeerRage", None, Some("Cooldown: 12.5 seconds")),
    ] {
        let ability =
            Ability::read(&data, &strings, &palette, &hero, listed(&hero, button)).unwrap();
        assert_eq!(
            ability.cost.as_ref().map(plain).as_deref(),
            cost,
            "{button}"
        );
        assert_eq!(
            ability.cooldown.as_ref().map(plain).as_deref(),
            cooldown,
            "{button}"
        );
    }
}

#[test]
fn an_override_keeps_its_colours() {
    let (data, strings, palette) = (data(), strings(), palette());
    let hero = Hero::read(&data, "Seer").unwrap();
    let nova = Ability::read(&data, &strings, &palette, &hero, listed(&hero, "SeerNova")).unwrap();
    assert_eq!(
        nova.cooldown.map(|cooldown| cooldown.runs),
        Some(vec![
            Run::Text {
                text: "Cooldown: ".to_owned(),
                color: None
            },
            Run::Text {
                text: "80 seconds".to_owned(),
                color: palette.color("#TooltipNumbers")
            },
        ])
    );
}

/// A hero of one ability (`entry`: its `<HeroAbilArray>` attributes), without a command
/// card, and the entries `rest`.
fn lone(entry: &str, rest: &str) -> (GameData, Hero) {
    let mut data = GameData::default();
    data.add_catalog(&format!(
        r#"<Catalog>
          <CHero id="Lone">
            <HeroAbilArray {entry}><Flags index="ShowInHeroSelect" value="1"/></HeroAbilArray>
          </CHero>
          <CButton id="LoneButton">
            <Name value="Button/Name/##id##"/>
            <Tooltip value="Button/Tooltip/##id##"/>
          </CButton>
          {rest}
        </Catalog>"#
    ))
    .unwrap();
    let hero = Hero::read(&data, "Lone").unwrap();
    (data, hero)
}

#[test]
fn a_hero_without_a_command_card_keys_its_abilities_by_their_flags_alone() {
    let (_, hero) = lone(r#"Abil="LoneAbil" Button="LoneButton""#, "");
    assert_eq!(hero.abilities().len(), 1);
    assert_eq!(hero.abilities()[0].key, None);
    let mut data = GameData::default();
    data.add_catalog(r#"<Catalog><CHero id="Bare"/></Catalog>"#)
        .unwrap();
    assert!(Hero::read(&data, "Bare").unwrap().abilities().is_empty());
}

#[test]
fn an_ability_that_cannot_be_read_is_an_error() {
    let strings: GameStrings = "Button/Name/LoneButton=Lone\nButton/Tooltip/LoneButton=Alone.\n"
        .parse()
        .unwrap();
    let read = |data: &GameData, hero: &Hero, strings: &GameStrings| {
        Ability::read(data, strings, &palette(), hero, &hero.abilities()[0])
    };

    let (data, hero) = lone(r#"Abil="LoneAbil" Button="LoneButton""#, "");
    assert!(matches!(
        read(&data, &hero, &GameStrings::default()),
        Err(TextError::MissingString(key)) if key == "Button/Name/LoneButton"
    ));
    // Its ability is not in the data: there is no cost or cooldown to read.
    assert!(matches!(
        read(&data, &hero, &strings),
        Err(TextError::Lookup(LookupError::UnknownEntry { .. }))
    ));

    let (data, hero) = lone(r#"Button="Unnamed""#, r#"<CButton id="Unnamed"/>"#);
    assert!(matches!(
        read(&data, &hero, &strings),
        Err(TextError::Unset { field: "Name", .. })
    ));

    // A cost or cooldown text its key does not find.
    let (data, hero) = lone(
        r#"Abil="LoneAbil" Button="LoneButton""#,
        r#"<CAbilEffectInstant id="LoneAbil"><Cost><Cooldown TimeUse="3"/></Cost></CAbilEffectInstant>"#,
    );
    assert!(matches!(
        read(&data, &hero, &strings),
        Err(TextError::MissingString(key)) if key == "UI/AbilTooltipCooldownPlural"
    ));
    let (data, hero) = lone(
        r#"Abil="LoneAbil" Button="Costly""#,
        r#"<CAbilEffectInstant id="LoneAbil"><Cost><Vital index="Energy" value="5"/></Cost></CAbilEffectInstant>
          <CButton id="Costly" parent="LoneButton"><TooltipVitalName index="Energy" value="UI/Gone"/></CButton>"#,
    );
    let costly: GameStrings = "Button/Name/Costly=Costly\nButton/Tooltip/Costly=Costs.\n"
        .parse()
        .unwrap();
    assert!(matches!(
        read(&data, &hero, &costly),
        Err(TextError::MissingString(key)) if key == "UI/Gone"
    ));
}

#[test]
fn an_override_that_names_no_string_is_its_own_text() {
    let (data, hero) = lone(
        r#"Abil="LoneAbil" Button="Literal""#,
        r#"<CAbilEffectInstant id="LoneAbil"><Cost><Cooldown TimeUse="3"/></Cost></CAbilEffectInstant>
          <CButton id="Literal" parent="LoneButton">
            <TooltipCooldownOverrideText value="10 Seconds"/>
            <TooltipVitalName index="Energy" value="UI/Tooltip/Abil/Mana"/>
            <TooltipVitalOverrideText index="Energy" value="13 per second"/>
          </CButton>"#,
    );
    let strings: GameStrings = "Button/Name/Literal=Literal
Button/Tooltip/Literal=Literally.
UI/Tooltip/Abil/Mana=Mana: %1
e_gameUIStringCooldownColon=Cooldown:\x20
"
    .parse()
    .unwrap();
    let ability = Ability::read(&data, &strings, &palette(), &hero, &hero.abilities()[0]).unwrap();
    assert_eq!(
        ability.cost.as_ref().map(plain).as_deref(),
        Some("Mana: 13 per second")
    );
    assert_eq!(
        ability.cooldown.as_ref().map(plain).as_deref(),
        Some("Cooldown: 10 Seconds")
    );
}
