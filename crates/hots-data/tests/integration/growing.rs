//! Numbers that grow with the hero's level.

use hots_data::hero::LevelScaling;
use hots_data::markup::Markup;
use hots_data::number::Precision;
use hots_data::tooltip::{Context, Growing, Run, Scaling, render};

use crate::game_support::{data, palette};

fn runs(markup: &str) -> Vec<Run> {
    let data = data();
    let scaling = LevelScaling::of_hero(&data, "Seer").unwrap();
    let markup: Markup = markup.parse().unwrap();
    let rendered = render(
        &markup,
        &Context {
            data: &data,
            palette: &palette(),
            scaling: Scaling::Levels(&scaling),
        },
    );
    assert!(rendered.failures.is_empty(), "{:?}", rendered.failures);
    rendered.runs
}

fn text(text: &str) -> Run {
    Run::Text {
        text: text.to_owned(),
        color: None,
    }
}

fn growing(value: f64, digits: u8) -> Run {
    Run::Growing {
        number: Growing {
            value,
            per_level: 0.04,
            precision: Precision::new(digits).unwrap(),
        },
        color: None,
    }
}

#[test]
fn a_number_that_grows_with_the_level_is_a_run_of_its_own() {
    assert_eq!(
        runs(
            "<d ref=\"Effect,SeerDreadDamage,Amount\"/> and \
             <d ref=\"Effect,SeerDreadDamage,Amount*0.25\" precision=\"2\"/> but \
             <d ref=\"Behavior,SeerQuick,Duration\"/>."
        ),
        [
            growing(85.0, 0),
            text(" and "),
            growing(21.25, 2),
            text(" but 4."),
        ]
    );
}

#[test]
fn an_arrays_first_field_grows_with_or_without_its_index() {
    // Uther's Divine Storm deals `Amount[0]`, and what grows is `Amount`.
    assert_eq!(
        runs("<d ref=\"Effect,SeerDreadDamage,Amount[0]\"/>"),
        [growing(85.0, 0)]
    );
}

#[test]
fn a_ratio_of_two_growing_fields_does_not_grow() {
    assert_eq!(
        runs("<d ref=\"Effect,SeerDreadDamage,Amount/Effect,SeerDreadDamage,Amount*100\"/>"),
        [text("100")]
    );
}

#[test]
fn a_growing_number_takes_the_colour_around_it() {
    assert_eq!(
        runs("<c val=\"#TooltipNumbers\"><d ref=\"Effect,SeerDreadDamage,Amount\"/></c>"),
        [Run::Growing {
            number: Growing {
                value: 85.0,
                per_level: 0.04,
                precision: Precision::default(),
            },
            color: palette().color("#TooltipNumbers"),
        }]
    );
}
