//! A number at a hero's level, over any number the data holds.

use bolero::{TypeGenerator, check};
use hots_data::number::Precision;
use hots_data::tooltip::Growing;

/// A hero's level.
#[derive(Debug, Clone, Copy, TypeGenerator)]
struct Level(#[generator(0u8..=30)] u8);

#[derive(Debug, Clone, Copy, TypeGenerator)]
struct GrowingScenario {
    #[generator(1u16..)]
    quarters: u16,
    /// Hundredths of growth per level.
    #[generator(1u8..=10)]
    percent: u8,
    level: Level,
}

#[test]
fn each_level_multiplies_the_number_by_its_growth() {
    check!()
        .with_type::<GrowingScenario>()
        .for_each(|scenario| {
            let number = Growing {
                value: f64::from(scenario.quarters) / 4.0,
                per_level: f64::from(scenario.percent) / 100.0,
                precision: Precision::default(),
            };
            let Level(level) = scenario.level;
            assert!((number.at(0) - number.value).abs() < f64::EPSILON * number.value);
            let ratio = number.at(level + 1) / number.at(level);
            // The game holds the growth in steps of 1/4096.
            assert!(
                (ratio - (1.0 + number.per_level)).abs() <= 0.5 / 4096.0 + 1e-9,
                "{ratio}"
            );
            assert!(((ratio * 4096.0).round() - ratio * 4096.0).abs() < 1e-6);
        });
}
