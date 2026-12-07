use bolero::check;
use hots_data::formula::{DataRef, Formula, FormulaError};

use crate::formula_support::{FormulaScenario, RefSlot, same};
use crate::path_support::PathScenario;

#[test]
fn a_formula_is_read_left_to_right_as_the_game_reads_it() {
    check!()
        .with_type::<FormulaScenario>()
        .for_each(|scenario| {
            let formula: Formula = scenario.text().parse().unwrap();
            let value = formula.evaluate(&mut RefSlot::resolve).unwrap();
            assert!(
                same(value, scenario.value()),
                "{} = {value}, not {}",
                scenario.text(),
                scenario.value()
            );
        });
}

#[test]
fn operators_take_no_precedence() {
    let value = |text: &str| {
        text.parse::<Formula>()
            .unwrap()
            .evaluate(&mut RefSlot::resolve)
            .unwrap()
    };
    assert!(same(value("1+2*3"), 9.0));
    assert!(same(value("2*(3+4)"), 14.0));
    assert!(same(value("10 - 4 / 2"), 3.0));
    assert!(same(value("1 - Effect,Half,Amount * 100"), 50.0));
    assert!(same(value("100* (4 + 2 / 4 + -1) "), 50.0));
    assert!(same(value("Effect,Half,Amount*(-100)"), -50.0));
    assert!(same(value(".5 + 0.25"), 0.75));
}

#[test]
fn the_games_slips_read_as_the_game_reads_them() {
    let value = |text: &str, fields: &[(&str, f64)]| {
        text.parse::<Formula>()
            .unwrap()
            .evaluate(&mut |data| {
                fields
                    .iter()
                    .find(|(entry, _)| *entry == data.entry())
                    .map(|(_, value)| *value)
                    .ok_or(())
            })
            .unwrap()
    };
    let close = |left: f64, right: f64| (left - right).abs() < 1e-9;
    // A `)` that closes nothing is read past (four talents).
    assert!(close(
        value("100*(1-Effect,V,Amount))", &[("V", 0.5)]),
        50.0
    ));
    assert!(close(
        value("Effect,V,Amount) -1 *100", &[("V", 0.5)]),
        -50.0
    ));
    // Of two operators the last counts: Anduin's Light of Stormwind shows 60, not -61.
    let anduin = "(1-Effect,V,Cost[0].CooldownTimeUse)*-1";
    assert!(close(value(anduin, &[("V", -60.0)]), 60.0));
    // Medivh's Temporal Flux, 9 %; Junkrat's Gotta Trap 'Em All!, 5 seconds.
    let medivh = "--100*Effect,V,Cost[0].Fraction.Cooldown";
    assert!(close(value(medivh, &[("V", -0.09)]), 9.0));
    let junkrat = "*-Talent,V,AbilityModificationArray[0].Modifications[0].Value";
    assert!(close(value(junkrat, &[("V", -5.0)]), 5.0));
    // A term without an operator takes the one before: Gazlowe's Superior Schematics, 60 %.
    let gazlowe = "100(100*Effect,V,MultiplicativeModifierArray[SuperiorSchematics].Modifier)";
    assert!(close(value(gazlowe, &[("V", -0.4)]), 60.0));
    // A `,` after a reference is read past: Zul'jin's Lacerate, 0.5 seconds.
    let zuljin = "Behavior,Long,Duration-Behavior,Short,Duration,";
    assert!(close(value(zuljin, &[("Long", 2.5), ("Short", 2.0)]), 0.5));
    // A `.` before the field is read past: Imperius's Solarion's Fire, a 30 % slow.
    let imperius = "Behavior,V,.Modification.UnifiedMoveSpeedFactor*(-100)";
    assert!(close(value(imperius, &[("V", -0.3)]), 30.0));
}

#[test]
fn a_statistic_of_the_running_match_is_named_not_computed() {
    for (text, statistic) in [
        (
            "$BehaviorStackCount:KelThuzadMasterOfTheColdDarkToken$",
            "BehaviorStackCount:KelThuzadMasterOfTheColdDarkToken",
        ),
        // Auriel's energy with the quest's tokens.
        (
            "Unit,HeroAuriel,EnergyMax+($BehaviorTokenCount:ReservoirToken$*Behavior,B,Modification.VitalMaxArray[Energy])",
            "BehaviorTokenCount:ReservoirToken",
        ),
    ] {
        assert_eq!(
            text.parse::<Formula>(),
            Err(FormulaError::Statistic(statistic.into())),
            "{text}"
        );
    }
    assert_eq!(
        "1+$Unclosed".parse::<Formula>(),
        Err(FormulaError::UnexpectedEnd)
    );
}

#[test]
fn a_reference_names_its_catalog_entry_and_field() {
    let formula: Formula =
        "-Talent,Zul'jinAmaniHide,AbilityModificationArray[0].Modifications[1].Value*100"
            .parse()
            .unwrap();
    let refs: Vec<_> = formula
        .refs()
        .map(|data| (data.catalog().name(), data.entry(), data.path().to_string()))
        .collect();
    assert_eq!(
        refs,
        [(
            "Talent",
            "Zul'jinAmaniHide",
            "AbilityModificationArray[0].Modifications[1].Value".to_owned()
        )]
    );
}

#[test]
fn a_nested_value_is_rounded_at_its_own_precision_before_it_is_used() {
    let resolve = &mut |_: &_| Ok::<_, ()>(3.875);
    let volley: Formula = "([d ref='Behavior,GallShadowboltVolleyCaster,Duration' player='0'/]*5)"
        .parse()
        .unwrap();
    assert!(
        same(volley.evaluate(resolve).unwrap(), 20.0),
        "3.875 shows as 4: 4 * 5 bolts"
    );
    let precise: Formula = "[d ref='Behavior,B,Duration' precision='1'/] * 2"
        .parse()
        .unwrap();
    assert!(same(precise.evaluate(resolve).unwrap(), 7.8));
    assert_eq!(
        precise.refs().count(),
        1,
        "the nested formula's references count"
    );
}

#[test]
fn a_failed_reference_fails_the_formula() {
    let formula: Formula = "1 + Effect,Missing,Amount".parse().unwrap();
    assert_eq!(
        formula.evaluate(&mut RefSlot::resolve),
        Err("unknown Missing".to_owned())
    );
}

#[test]
fn a_reference_shows_as_written() {
    check!().with_type::<PathScenario>().for_each(|path| {
        let text = format!("Effect,Bolt,{}", path.text());
        let field: DataRef = text.parse().unwrap();
        assert_eq!(field.to_string(), text);
    });
}
