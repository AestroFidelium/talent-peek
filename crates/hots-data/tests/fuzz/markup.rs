use bolero::check;
use hots_data::markup::Markup;

#[test]
fn markup_parsing_is_total_and_its_display_reads_back_the_same() {
    check!().for_each(|bytes: &[u8]| {
        if let Ok(text) = std::str::from_utf8(bytes)
            && let Ok(markup) = text.parse::<Markup>()
        {
            let shown = markup.to_string();
            assert_eq!(
                shown.parse::<Markup>().map(|again| again.to_string()),
                Ok(shown)
            );
        }
    });
}

#[test]
fn the_games_loose_markup_is_read_as_the_game_reads_it() {
    for (written, read) in [
        // A stray closing tag is ignored, an unclosed one ends with the text.
        ("a</c> b</c>", "a b"),
        (
            "<s val=\"StandardTooltipDetails\">4 seconds",
            "<s val=\"StandardTooltipDetails\">4 seconds</s>",
        ),
        // The line break, in the three ways the texts write it.
        ("a<n/>b</n><n>c", "a<n/>b<n/><n/>c"),
        // Closing an outer tag closes the ones inside it.
        (
            "<c val=\"#A\"><s val=\"B\">x</c>y",
            "<c val=\"#A\"><s val=\"B\">x</s></c>y",
        ),
        // Attributes need no space between them; names ignore case.
        (
            "<C VAL='#TooltipNumbers'><d ref=\"Effect,A,B\"Precision=\"2\"player=\"0\"/></C>",
            "<c val=\"#TooltipNumbers\"><d ref=\"Effect,A,B\" precision=\"2\"/></c>",
        ),
        (
            "<img path=\"@UI/Quest\" width=\"20\"height=\"22\"/>",
            "<img path=\"@UI/Quest\"/>",
        ),
        ("1 > 0", "1 > 0"),
        // A value holding a double quote is written in single ones.
        ("<c val='#A\"'>x</c>", "<c val='#A\"'>x</c>"),
        // A colour closed on itself colours nothing.
        ("<c val=\"#A\"/>b", "<c val=\"#A\"></c>b"),
    ] {
        let markup: Markup = written.parse().unwrap();
        assert_eq!(markup.to_string(), read, "{written}");
    }
}

#[test]
fn malformed_markup_is_refused() {
    for text in [
        "<",
        "a <c val=\"x\"",
        "<lang rule=\"plural\">",
        "<c>x</c>",
        "<c val=x>",
        "<c val=\"x>",
        "<d precision=\"2\"/>",
        "<d ref=\"x\" precision=\"12\"/>",
        "<img/>",
        "< c val=\"x\">",
        "<c =\"x\">",
        "a</c",
        "<c data-val=\"x\">",
    ] {
        assert!(text.parse::<Markup>().is_err(), "{text:?}");
    }
}

#[test]
fn string_tables_read_any_text() {
    check!().for_each(|bytes: &[u8]| {
        if let Ok(text) = std::str::from_utf8(bytes) {
            let _ = text.parse::<hots_data::strings::GameStrings>();
        }
    });
}
