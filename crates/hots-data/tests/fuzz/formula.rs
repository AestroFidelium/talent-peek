use bolero::check;
use hots_data::formula::{DataRef, Formula};

#[test]
fn formula_parsing_is_total() {
    check!().for_each(|bytes: &[u8]| {
        if let Ok(text) = std::str::from_utf8(bytes)
            && let Ok(formula) = text.parse::<Formula>()
        {
            let _ = formula.evaluate(&mut |_| Ok::<_, ()>(1.0));
        }
    });
}

#[test]
fn malformed_formulas_are_refused() {
    for text in [
        "",
        " ",
        "1+",
        "1-",
        "-",
        "Effect,A,B,,",
        "(1",
        "Effects,A,B",
        "Effect,A,",
        "Effect,A",
        "Effect,,Amount",
        "Effect,A,B[",
        "Effect,A[0],Amount",
        "Effect,A B,Amount",
        "[d player='0'/]",
        "[d ref='1' precision='x'/]",
        "[d ref='1'",
        "[d ref",
        "[d ref=",
        "[d ref:'1'/]",
        "[d ref=1/]",
        "[d ref='1' color='x'/]",
        "[e ref='1'/]",
    ] {
        assert!(text.parse::<Formula>().is_err(), "{text:?}");
    }
}

#[test]
fn deep_nesting_is_refused_without_exhausting_the_stack() {
    let deep = format!("{}1{}", "(".repeat(100_000), ")".repeat(100_000));
    assert!(deep.parse::<Formula>().is_err());
    let negations = format!("{}1", "-(".repeat(50_000));
    assert!(negations.parse::<Formula>().is_err());
}

#[test]
fn a_lone_reference_takes_nothing_after_it() {
    for text in [
        "Effect,Bolt,Amount+1",
        "Effect,Bolt,Amount ",
        "(Effect,Bolt,Amount)",
        // The slips a formula reads past are no reference.
        "Effect,Bolt,Amount,",
        "Effect,Bolt,.Amount",
    ] {
        assert!(text.parse::<DataRef>().is_err(), "{text:?}");
    }
}
