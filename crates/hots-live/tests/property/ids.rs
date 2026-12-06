use bolero::check;
use hots_live::player::{PlayerId, Team};
use hots_live::toon::ToonHandle;

use crate::ids_support::ToonParts;

#[test]
fn a_player_id_is_one_to_max() {
    check!().with_type::<u8>().for_each(|&n| {
        let id = PlayerId::new(n);
        assert_eq!(id.is_some(), (1..=PlayerId::MAX).contains(&n));
        assert_eq!(id.map(PlayerId::get), id.is_some().then_some(n));
        assert_eq!(PlayerId::try_from(i64::from(n)).ok(), id);
    });
}

#[test]
fn a_player_id_from_a_stream_integer_is_checked() {
    check!().with_type::<i64>().for_each(|&n| {
        let id = PlayerId::try_from(n);
        assert_eq!(id.is_ok(), (1..=i64::from(PlayerId::MAX)).contains(&n));
    });
}

#[test]
fn teams_are_one_and_two() {
    check!().with_type::<i64>().for_each(|&n| {
        let team = Team::try_from(n);
        assert_eq!(team.map(i64::from).ok(), (n == 1 || n == 2).then_some(n));
    });
}

#[test]
fn a_toon_handle_reads_and_shows_as_written() {
    check!().with_type::<ToonParts>().for_each(|parts| {
        let toon: ToonHandle = parts.text().parse().unwrap();
        assert_eq!(
            (toon.region(), toon.realm(), toon.id()),
            (parts.region, parts.realm, parts.id)
        );
        assert_eq!(toon.to_string(), parts.text());
    });
}
