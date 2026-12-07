use bolero::check;
use hots_data::constant::{ConstantError, ConstantExpr};

#[test]
fn constant_parsing_is_total() {
    check!().for_each(|bytes: &[u8]| {
        if let Ok(text) = std::str::from_utf8(bytes)
            && let Ok(expr) = text.parse::<ConstantExpr>()
        {
            let _ = expr.evaluate(&mut |_| Ok::<_, ()>(1.0));
        }
    });
}

#[test]
fn malformed_constants_are_refused() {
    for text in [
        "",
        "(",
        "+(",
        "+()",
        "+(1",
        "+(1 2))",
        "1 2",
        "negate(1 2)",
        "floor()",
        "ceil(1)",
        "$",
        "$Base(",
        "abs 1",
        "*($A,$B)",
    ] {
        assert!(text.parse::<ConstantExpr>().is_err(), "{text:?}");
    }
    let deep = format!("{}1{}", "+(".repeat(100_000), ")".repeat(100_000));
    assert!(deep.parse::<ConstantExpr>().is_err());
}

#[test]
fn an_operation_given_the_wrong_number_of_arguments_names_itself() {
    for (text, name, count) in [
        ("+()", "+", 0),
        ("-()", "-", 0),
        ("*()", "*", 0),
        ("/()", "/", 0),
        ("max()", "max", 0),
        ("min()", "min", 0),
        ("negate(1 2)", "negate", 2),
        ("floor()", "floor", 0),
        ("round()", "round", 0),
        ("sqrt(1 2)", "sqrt", 2),
    ] {
        assert!(
            matches!(
                text.parse::<ConstantExpr>(),
                Err(ConstantError::Arity { op, found }) if op == name && found == count
            ),
            "{text}"
        );
    }
}
