use bolero::check;
use hots_data::constant::ConstantExpr;

use crate::constant_support::{ConstSlot, ConstantScenario};
use crate::formula_support::same;

#[test]
fn a_constant_expression_evaluates_as_its_operations_say() {
    check!()
        .with_type::<ConstantScenario>()
        .for_each(|scenario| {
            let expr: ConstantExpr = scenario.text().parse().unwrap();
            let value = expr.evaluate(&mut ConstSlot::resolve).unwrap();
            assert!(
                same(value, scenario.value()),
                "{} = {value}, not {}",
                scenario.text(),
                scenario.value()
            );
        });
}

#[test]
fn the_games_own_constants_read() {
    let value = |text: &str| {
        text.parse::<ConstantExpr>()
            .unwrap()
            .evaluate(&mut ConstSlot::resolve)
            .unwrap()
    };
    assert!(same(value("/($Base 480)"), 80.0 / 480.0));
    assert!(same(value("*(-(+($Base 1) 16) 0.5)"), 32.5));
    assert!(same(value("negate($Base)"), -80.0));
    assert!(same(value("-($Base)"), -80.0));
    assert!(same(value("max(1 $Unit_Radius2)"), 1.0));
    assert!(same(value("floor(2.75)"), 2.0));
    // Xalatath's.
    assert!(same(value("round(2.5)"), 3.0));
    assert!(same(value("round(/(7 2.8))"), 3.0));
    assert!(same(value("*(4 /(sqrt(9) 2))"), 6.0));
    assert!(same(value(" 42 "), 42.0));
    assert!(same(value("$Base"), 80.0));
}
