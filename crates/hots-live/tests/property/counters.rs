use bolero::check;
use hots_live::player::PlayerId;
use hots_live::save::{Count, Counters};
use hots_live::tracker::GameLoop;

use crate::counters_support::{PoolScenario, added};

#[test]
fn a_pool_gives_the_counters_each_player_got_at_each_moment() {
    check!().with_type::<PoolScenario>().for_each(|scenario| {
        let counters = Counters::parse(&scenario.encode()).unwrap();
        let all = scenario.counters();
        for player in (1..=PlayerId::MAX).filter_map(PlayerId::new) {
            for at in (0..=4).map(GameLoop::new) {
                assert_eq!(
                    counters.added(player, at).as_ref(),
                    added(&all, player, at),
                    "player {} at {}",
                    player.get(),
                    at.get()
                );
            }
        }
    });
}

/// The count kept as `fixed` is written to half a hundredth, with no more decimals than it
/// takes.
fn assert_written(fixed: i32) {
    let written = serde_json::to_string(&Count::from_fixed(fixed)).unwrap();
    let exact = f64::from(fixed) / 4096.0;
    assert!(
        (written.parse::<f64>().unwrap() - exact).abs() <= 0.005 + 1e-9,
        "{exact} is written {written}"
    );
    if let Some((_, decimals)) = written.split_once('.') {
        assert!(decimals.len() <= 2 && !decimals.ends_with('0'), "{written}");
    }
}

#[test]
fn a_count_is_written_as_a_whole_number_or_with_two_decimals() {
    check!()
        .with_type::<i32>()
        .for_each(|&fixed| assert_written(fixed));
}

/// Few of the fractions need more digits when the parts are added up, as 1 + 0.14 does.
#[test]
fn every_fraction_is_written_with_two_decimals() {
    (-4096..=20 * 4096).for_each(assert_written);
}
