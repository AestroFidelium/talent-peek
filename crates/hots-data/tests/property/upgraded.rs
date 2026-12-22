//! A vehicle's number after any number of upgrades.

use bolero::{TypeGenerator, check};
use hots_data::number::Precision;
use hots_data::tooltip::Upgraded;

#[derive(Debug, Clone, Copy, TypeGenerator)]
struct UpgradedScenario {
    quarters: u16,
    /// Quarters each upgrade adds.
    step: i8,
    #[generator(0u16..=60)]
    upgrades: u16,
}

#[test]
fn each_upgrade_adds_the_same() {
    check!()
        .with_type::<UpgradedScenario>()
        .for_each(|scenario| {
            let number = Upgraded {
                value: f64::from(scenario.quarters) / 4.0,
                per_upgrade: f64::from(scenario.step) / 4.0,
                precision: Precision::default(),
            };
            assert_eq!(number.at(0).to_bits(), number.value.to_bits());
            let step = number.at(scenario.upgrades + 1) - number.at(scenario.upgrades);
            // Quarters this small are exact in an f64.
            assert_eq!(step.to_bits(), number.per_upgrade.to_bits());
        });
}
