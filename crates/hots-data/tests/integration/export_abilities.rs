//! What the abilities' module says of the talents an ability's tooltip appends, and of the
//! heroes' quests.

use std::collections::BTreeMap;

use hots_data::ability::Ability;
use hots_data::appended::Appended;
use hots_data::export::abilities_module;
use hots_data::number::Precision;
use hots_data::quest::Quest;
use hots_data::tooltip::{Growing, Rendered, Run};
use serde_json::{Value, json};

fn text(text: &str) -> Rendered {
    Rendered {
        runs: vec![Run::Text {
            text: text.to_owned(),
            color: None,
        }],
        failures: Vec::new(),
    }
}

/// The module's constants, by name.
fn constants(module: &str) -> BTreeMap<&str, Value> {
    module
        .split(";\n")
        .filter_map(|line| line.split_once("export const ")?.1.split_once(" = "))
        .map(|(name, value)| (name, serde_json::from_str(value).unwrap()))
        .collect()
}

#[test]
fn an_ability_lists_the_talents_it_appends() {
    let ability = Ability {
        id: "Parry".to_owned(),
        key: None,
        passive: false,
        name: "Parry".to_owned(),
        cost: None,
        cooldown: None,
        text: text("Parries."),
        appended: vec![
            Appended {
                talents: vec!["ShieldWall".to_owned(), "Overpower".to_owned()],
            },
            Appended {
                talents: vec!["Lionheart".to_owned()],
            },
        ],
        icon: None,
    };
    let module = abilities_module(
        &[("Varian".to_owned(), vec![ability])].into(),
        &BTreeMap::new(),
    );
    assert_eq!(
        constants(&module)["ABILITIES"]["Varian"][0],
        json!({
            "id": "Parry",
            "name": "Parry",
            "text": [{"text": "Parries."}],
            "appended": [
                ["ShieldWall", "Overpower"],
                ["Lionheart"]
            ]
        })
    );
}

#[test]
fn a_hero_lists_its_quests_and_one_without_is_left_out() {
    let quest = |icon: Option<&str>| Quest {
        id: "AxeQuest".to_owned(),
        name: "You Want Axe?".to_owned(),
        text: Rendered {
            runs: vec![
                Run::QuestIcon,
                Run::Growing {
                    number: Growing {
                        value: 1.5,
                        per_level: 0.04,
                        precision: Precision::HUNDREDTHS,
                    },
                    color: None,
                },
            ],
            failures: Vec::new(),
        },
        icon: icon.map(str::to_owned),
        counting: None,
    };
    let module = abilities_module(
        &BTreeMap::new(),
        &[
            ("Uther".to_owned(), vec![]),
            ("Zuljin".to_owned(), vec![quest(Some("axe")), quest(None)]),
        ]
        .into(),
    );
    let text = json!([{"icon": "quest"}, {"value": 1.5, "per_level": 0.04, "digits": 2}]);
    assert_eq!(
        constants(&module)["QUESTS"],
        json!({"Zuljin": [
            {"name": "You Want Axe?", "icon": "axe", "text": text},
            {"name": "You Want Axe?", "text": text}
        ]})
    );
}
