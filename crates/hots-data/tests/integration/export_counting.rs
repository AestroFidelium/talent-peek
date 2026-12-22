use std::collections::BTreeMap;

use hots_data::counting::{Counting, Goal, GoalKind, Place, Source};
use hots_data::export::{abilities_module, talents_module};
use hots_data::hotkey::{Hotkey, Label, Mark};
use hots_data::quest::Quest;
use hots_data::talent::TalentText;
use hots_data::tooltip::Rendered;
use serde_json::{Value, json};

/// The value of the constant `name` in a module.
fn constant(module: &str, name: &str) -> Value {
    let (_, rest) = module
        .split_once(&format!("export const {name} = "))
        .unwrap();
    let (json, _) = rest.split_once(";\n").unwrap();
    serde_json::from_str(json).unwrap()
}

#[test]
fn a_quest_says_how_it_counts() {
    let place = |source, offset, rank, of| Place {
        source,
        offset,
        rank,
        of,
    };
    let goal = |count, kind| Some(Goal { count, kind });
    for (counting, written) in [
        (None, None),
        (
            Some(Counting {
                goal: goal(80.0, GoalKind::Passed),
                place: place(Source::Talent, 0, 0, 1),
            }),
            Some(json!({"goal": 80.0, "goes_on": true})),
        ),
        (
            Some(Counting {
                goal: goal(5.0, GoalKind::Final),
                place: place(Source::Talent, 13, 1, 2),
            }),
            Some(json!({"goal": 5.0, "counter": {"offset": 13, "rank": 1, "of": 2}})),
        ),
        (
            Some(Counting {
                goal: goal(3.0, GoalKind::Gambit),
                place: place(Source::Talent, 0, 0, 1),
            }),
            Some(json!({"goal": 3.0, "gambit": true})),
        ),
        (
            Some(Counting {
                goal: None,
                place: place(Source::Hero, 0, 0, 3),
            }),
            Some(json!({"hero": true})),
        ),
    ] {
        let talent = TalentText {
            name: "Axes".to_owned(),
            short: None,
            hotkey: Hotkey {
                label: Label::Passive,
                mark: Some(Mark::Quest),
            },
            ability: None,
            text: Rendered::default(),
            counting,
        };
        let module = talents_module(&[("Axe".to_owned(), talent)].into(), &BTreeMap::new());
        let talent = &constant(&module, "TALENTS")["Axe"];
        assert_eq!(talent.get("counting"), written.as_ref());

        let quest = Quest {
            id: "Axe".to_owned(),
            name: "Axes".to_owned(),
            text: Rendered::default(),
            icon: None,
            counting,
        };
        let module = abilities_module(&BTreeMap::new(), &[("Olaf".to_owned(), vec![quest])].into());
        let quest = &constant(&module, "QUESTS")["Olaf"][0];
        assert_eq!(quest.get("counting"), written.as_ref());
    }
}
