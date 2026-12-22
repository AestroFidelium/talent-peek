use hots_data::data::GameData;
use hots_data::hero::LevelScaling;
use hots_data::markup::Markup;
use hots_data::palette::Color;
use hots_data::tooltip::{Context, Rendered, Run, Scaling, ValueError, render};

use crate::game_support::{data, palette};

fn hex(text: &str) -> Color {
    text.parse().unwrap()
}

fn run(text: &str, color: Option<Color>) -> Run {
    Run::Text {
        text: text.to_owned(),
        color,
    }
}

fn rendered(data: &GameData, scaling: &LevelScaling, markup: &str) -> Rendered {
    let markup: Markup = markup.parse().unwrap();
    render(
        &markup,
        &Context {
            data,
            palette: &palette(),
            scaling: Scaling::Levels(scaling),
        },
    )
}

#[test]
fn text_colours_lines_and_numbers_become_runs() {
    let data = data();
    let shown = rendered(
        &data,
        &LevelScaling::default(),
        "Dread <c val=\"#TooltipNumbers\"><d ref=\"Effect,SeerDreadDamage,MultiplicativeModifierArray[GrowingDread].Modifier*100\"/>%</c> more.<n/>\
         <img path=\"@UI/StormTalentInTextQuestIcon\"/><c val=\"#TooltipQuest\">Quest:</c> <s val=\"StandardTooltipHeader\">Up</s> \
         <d const=\"$BonusArmor\"/> for <d ref=\"Behavior,SeerQuick,Duration\"/> or <d ref=\"Behavior,SeerQuick,Duration\" precision=\"2\"/>",
    );
    assert_eq!(
        shown.runs,
        [
            run("Dread ", None),
            run("50%", Some(hex("bfd4fd"))),
            run(" more.\n", None),
            Run::QuestIcon,
            run("Quest:", Some(hex("e4b800"))),
            run(" ", None),
            run("Up", Some(hex("cbe8ff"))),
            run(" 25 for 4 or 3.88", None),
        ]
    );
    assert!(shown.failures.is_empty(), "{:?}", shown.failures);
}

#[test]
fn an_unknown_colour_keeps_the_colour_around_it() {
    let data = data();
    let shown = rendered(
        &data,
        &LevelScaling::default(),
        "<c val=\"#TooltipNumbers\">a<c val=\"#NoSuchColour\">b</c></c>",
    );
    assert_eq!(shown.runs, [run("ab", Some(hex("bfd4fd")))]);
}

#[test]
fn a_number_that_cannot_be_computed_shows_as_a_question_mark() {
    let data = data();
    let shown = rendered(
        &data,
        &LevelScaling::default(),
        "<d ref=\"Effect,SeerDreadDamage,Amount*\"/> <d ref=\"Effect,Missing,Amount\"/> <d ref=\"1/0\"/> \
         <d const=\"$Missing\"/> <img path=\"@UI/Elsewhere\"/>",
    );
    assert_eq!(shown.runs, [run("? ? ? ? ", None)]);
    let sources: Vec<_> = shown
        .failures
        .iter()
        .map(|failure| failure.written.as_str())
        .collect();
    assert_eq!(
        sources,
        [
            "Effect,SeerDreadDamage,Amount*",
            "Effect,Missing,Amount",
            "1/0",
            "$Missing",
            "@UI/Elsewhere"
        ]
    );
}

#[test]
fn a_statistic_of_the_running_match_shows_as_a_question_mark() {
    let data = data();
    let shown = rendered(
        &data,
        &LevelScaling::default(),
        "Total Damage Deflected: <d score=\"GenericHeroRealScoreValue1\" Precision=\"0\"/>, \
         stacks: <d ref=\"$BehaviorStackCount:SeerToken$\"/>",
    );
    assert_eq!(
        shown.runs,
        [run("Total Damage Deflected: ?, stacks: ?", None)]
    );
    let failures: Vec<_> = shown
        .failures
        .iter()
        .map(|failure| (failure.written.as_str(), &failure.error))
        .collect();
    assert_eq!(
        failures,
        [
            ("GenericHeroRealScoreValue1", &ValueError::Statistic),
            ("$BehaviorStackCount:SeerToken$", &ValueError::Statistic),
        ]
    );
}
