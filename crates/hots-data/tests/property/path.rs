use bolero::check;
use hots_data::path::FieldPath;

use crate::path_support::PathScenario;

#[test]
fn a_written_path_reads_back_segment_by_segment() {
    check!().with_type::<PathScenario>().for_each(|scenario| {
        let path: FieldPath = scenario.text().parse().unwrap();
        let read: Vec<_> = path
            .segments()
            .iter()
            .map(|segment| (segment.name(), segment.index()))
            .collect();
        let written: Vec<_> = scenario
            .segments
            .iter()
            .map(|segment| {
                (
                    segment.name.0.as_str(),
                    segment.index.as_ref().map(|index| index.0.as_str()),
                )
            })
            .collect();
        assert_eq!(read, written);
        assert_eq!(path.to_string(), scenario.text(), "a path shows as written");
    });
}
