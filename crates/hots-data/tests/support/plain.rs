//! Drawn text as plain text.

use hots_data::number::Precision;
use hots_data::tooltip::Run;

/// The runs' text: a growing number as at level 0, with its growth
/// (`85 (+4% per level)`), the quest icon as `[quest]`.
pub(crate) fn plain(runs: &[Run]) -> String {
    runs.iter()
        .map(|run| match run {
            Run::Text { text, .. } => text.clone(),
            Run::Growing { number, .. } => {
                let percent = Precision::HUNDREDTHS.format(number.per_level * 100.0);
                format!(
                    "{} (+{}% per level)",
                    number.precision.format(number.value).unwrap(),
                    percent.unwrap()
                )
            }
            Run::Upgraded { number, .. } => format!(
                "{} (+{} per upgrade)",
                number.precision.format(number.value).unwrap(),
                Precision::HUNDREDTHS.format(number.per_upgrade).unwrap()
            ),
            Run::QuestIcon => "[quest]".to_owned(),
        })
        .collect()
}
