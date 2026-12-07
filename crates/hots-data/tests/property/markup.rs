use bolero::check;
use hots_data::markup::{Markup, Piece, ValueSource};

use crate::markup_support::MarkupScenario;

fn values(pieces: &[Piece], out: &mut Vec<String>) {
    for piece in pieces {
        match piece {
            Piece::Value(tag) => out.push(match tag.source() {
                ValueSource::Formula(formula) => formula.to_string(),
                ValueSource::Constant(name) | ValueSource::Statistic(name) => name.to_string(),
            }),
            Piece::Color { content, .. } | Piece::Style { content, .. } => {
                values(content.pieces(), out);
            }
            Piece::Text(_) | Piece::Newline | Piece::Image { .. } => {}
        }
    }
}

#[test]
fn written_markup_reads_back_as_written() {
    check!().with_type::<MarkupScenario>().for_each(|scenario| {
        let markup: Markup = scenario.text().parse().unwrap();
        assert_eq!(markup.to_string(), scenario.text());
        let mut read = Vec::new();
        values(markup.pieces(), &mut read);
        assert_eq!(read, scenario.values());
    });
}
