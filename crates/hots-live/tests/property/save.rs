use bolero::check;
use hots_live::format::mpq::Archive;
use hots_live::save::{Counters, RejoinSave};

use crate::save_support::SaveScenario;

#[test]
fn a_save_gives_each_seated_player_their_account_and_totals() {
    check!().with_type::<SaveScenario>().for_each(|scenario| {
        let save = RejoinSave::parse(&scenario.details(), &scenario.scores()).unwrap();
        assert_eq!(save.players(), scenario.expected());
        assert_eq!(save.counters(), None);
        let counters = Counters::parse(&scenario.pool.encode()).unwrap();
        let save = save.with_counters(counters.clone());
        assert_eq!(save.players(), scenario.expected());
        assert_eq!(save.counters(), Some(&counters));
    });
}

#[test]
fn a_save_reads_the_same_from_its_archive() {
    check!().with_type::<SaveScenario>().for_each(|scenario| {
        let archive = Archive::open(scenario.archive()).unwrap();
        let save = RejoinSave::read(&archive).unwrap();
        assert_eq!(save.players(), scenario.expected());
        assert_eq!(
            Counters::read(&archive),
            Counters::parse(&scenario.pool.encode())
        );
    });
}
