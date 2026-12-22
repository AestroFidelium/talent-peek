use std::collections::BTreeMap;

use hots_data::ability::Ability;
use hots_data::export::vehicles_module;
use hots_data::layout::Key;
use hots_data::number::Precision;
use hots_data::tooltip::{Rendered, Run, Upgraded};
use serde_json::{Value, json};

#[test]
fn a_vehicle_lists_its_abilities_with_numbers_that_grow_by_upgrades() {
    let number = |precision| Run::Upgraded {
        number: Upgraded {
            value: 45.0,
            per_upgrade: 3.8,
            precision,
        },
        color: Some("bfd4fd".parse().unwrap()),
    };
    let smash = Ability {
        id: "GolemSmash".to_owned(),
        key: Some(Key::Q),
        passive: false,
        name: "Smash".to_owned(),
        cost: None,
        cooldown: None,
        text: Rendered {
            runs: vec![number(Precision::default()), number(Precision::HUNDREDTHS)],
            failures: Vec::new(),
        },
        appended: Vec::new(),
        icon: Some("golem_smash".to_owned()),
    };
    let vehicles = BTreeMap::from([("Golem".to_owned(), vec![smash])]);
    let module = vehicles_module(&vehicles);
    let value = module
        .split_once("export const VEHICLES = ")
        .unwrap()
        .1
        .trim_end()
        .trim_end_matches(';');
    assert_eq!(
        serde_json::from_str::<Value>(value).unwrap(),
        json!({"Golem": [{
            "id": "GolemSmash",
            "key": "Q",
            "name": "Smash",
            "icon": "golem_smash",
            "text": [
                {"value": 45.0, "per_upgrade": 3.8, "color": "bfd4fd"},
                {"value": 45.0, "per_upgrade": 3.8, "digits": 2, "color": "bfd4fd"},
            ],
        }]})
    );
}
