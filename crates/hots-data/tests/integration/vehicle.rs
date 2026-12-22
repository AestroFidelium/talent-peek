use hots_data::ability::Ability;
use hots_data::data::LookupError;
use hots_data::layout::Key;
use hots_data::number::Precision;
use hots_data::tooltip::{Run, Upgraded};
use hots_data::vehicle::Vehicle;

use crate::game_support::palette;
use crate::golem_support::{data, strings};

fn text(text: &str) -> Run {
    Run::Text {
        text: text.to_owned(),
        color: None,
    }
}

#[test]
fn a_vehicle_shows_the_buttons_of_its_command_card_by_their_keys() {
    let golem = Vehicle::read(&data(), "Golem").unwrap();
    let card: Vec<_> = golem
        .abilities()
        .iter()
        .map(|listed| (listed.key.unwrap(), listed.button.as_str(), listed.passive))
        .collect();
    assert_eq!(
        card,
        [
            (Key::Q, "GolemSmash", false),
            // Of two buttons on a key, the last: the one before it only shows meanwhile.
            (Key::W, "GolemRoar", false),
            (Key::R, "GolemHide", true),
            (Key::D, "GolemLeave", false),
            // Not GolemFly on Z: the data has no such ability.
        ]
    );
}

#[test]
fn a_unit_without_a_card_has_no_abilities_and_one_the_data_lacks_is_an_error() {
    assert!(
        Vehicle::read(&data(), "Statue")
            .unwrap()
            .abilities()
            .is_empty()
    );
    assert!(matches!(
        Vehicle::read(&data(), "Gone"),
        Err(LookupError::UnknownEntry { id, .. }) if &*id == "Gone"
    ));
    // One the map never upgrades.
    assert!(Vehicle::read(&data(), "HeroSeer").is_ok());
}

#[test]
fn a_vehicles_numbers_grow_with_its_upgrades() {
    let (data, strings, palette) = (data(), strings(), palette());
    let golem = Vehicle::read(&data, "Golem").unwrap();
    let read = |at: usize| {
        Ability::of_vehicle(&data, &strings, &palette, &golem, &golem.abilities()[at]).unwrap()
    };
    let smash = read(0);
    assert_eq!(smash.name, "Smash");
    assert_eq!(smash.key, Some(Key::Q));
    assert_eq!(smash.icon.as_deref(), Some("golem_smash"));
    assert!(smash.appended.is_empty());
    assert_eq!(
        smash.text.runs,
        [
            text("Deals "),
            Run::Upgraded {
                number: Upgraded {
                    value: 150.0,
                    per_upgrade: 12.0,
                    precision: Precision::default(),
                },
                color: None,
            },
            text(" damage."),
        ]
    );
    assert_eq!(smash.cooldown.unwrap().runs, [text("Cooldown: 6 seconds")]);
    // Three ticks of 10, each of which half a point stronger per upgrade.
    assert_eq!(
        read(1).text.runs[1],
        Run::Upgraded {
            number: Upgraded {
                value: 30.0,
                per_upgrade: 1.5,
                precision: Precision::new(1).unwrap(),
            },
            color: None,
        }
    );
    assert_eq!(read(3).text.runs, [text("Leaves.")]);
}

/// What does not add the same with every upgrade shows as it is without one.
#[test]
fn a_number_that_does_not_grow_evenly_is_shown_as_it_starts() {
    let mut data = data();
    data.add_catalog(
        r#"<Catalog>
          <CUnit id="Tower"><CardLayouts>
            <LayoutButtons Face="TowerShot" AbilCmd="TowerShot,Execute" Slot="Ability1"/>
          </CardLayouts></CUnit>
          <CUpgrade id="TowerUpgrade">
            <EffectArray Reference="Effect,GolemSmashDamage,Amount" Value="150"/>
          </CUpgrade>
          <CAbilEffectTarget id="TowerShot"/>
          <CButton id="TowerShot"/>
        </Catalog>"#,
    )
    .unwrap();
    let mut strings = strings();
    strings.extend(
        "Button/Name/TowerShot=Shot\nButton/Tooltip/TowerShot=<d ref=\"300/Effect,GolemSmashDamage,Amount\"/>\n"
            .parse::<hots_data::strings::GameStrings>()
            .unwrap(),
    );
    let tower = Vehicle::read(&data, "Tower").unwrap();
    let shot =
        Ability::of_vehicle(&data, &strings, &palette(), &tower, &tower.abilities()[0]).unwrap();
    assert_eq!(shot.text.runs, [text("2")]);
}
