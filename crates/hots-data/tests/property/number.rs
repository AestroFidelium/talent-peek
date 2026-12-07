use bolero::{TypeGenerator, check};
use hots_data::number::Precision;

/// A value with up to four decimals, and the precision it is shown at.
#[derive(Debug, TypeGenerator)]
struct Shown {
    #[generator(-10_000_000i32..=10_000_000)]
    ten_thousandths: i32,
    #[generator(0u8..=4)]
    precision: u8,
}

#[test]
fn a_shown_value_is_the_value_rounded_with_no_trailing_zeros() {
    check!().with_type::<Shown>().for_each(|shown| {
        let value = f64::from(shown.ten_thousandths) / 10_000.0;
        let precision = Precision::new(shown.precision).unwrap();
        let text = precision.format(value).unwrap();
        let read: f64 = text.parse().unwrap();
        let unit = 10f64.powi(-i32::from(shown.precision));
        assert!(
            (read - value).abs() <= unit / 2.0 + 1e-9,
            "{value} at {} shows as {text}",
            shown.precision
        );
        let decimals = text
            .split_once('.')
            .map_or(0, |(_, fraction)| fraction.len());
        assert!(decimals <= usize::from(shown.precision), "{text}");
        assert!(!text.ends_with('0') || !text.contains('.'), "{text}");
        assert!(!text.ends_with('.'), "{text}");
        assert_ne!(text, "-0");
    });
}

#[test]
fn halves_round_away_from_zero() {
    let whole = Precision::default();
    let two = Precision::new(2).unwrap();
    for (precision, value, shown) in [
        (whole, 3.875, "4"),
        (whole, 1.5, "2"),
        (whole, 2.5, "3"),
        (whole, -2.5, "-3"),
        (whole, -0.4, "0"),
        (whole, 129.999_999_999_999_97, "130"),
        (two, 0.125, "0.13"),
        (two, 50.0, "50"),
        (two, 0.1 + 0.2, "0.3"),
    ] {
        assert_eq!(precision.format(value).as_deref(), Some(shown), "{value}");
    }
    assert_eq!(whole.format(f64::INFINITY), None);
    assert_eq!(whole.format(f64::NAN), None);
}

#[test]
fn a_precision_is_a_digit() {
    assert_eq!("2".parse(), Ok(Precision::new(2).unwrap()));
    assert_eq!(Precision::new(9).map(Precision::digits), Some(9));
    assert_eq!(Precision::new(10), None);
    for text in ["", "x", "10", "-1", "1.5"] {
        assert!(text.parse::<Precision>().is_err(), "{text:?}");
    }
}
