use hots_data::palette::Color;

use crate::game_support::palette;

fn color(hex: &str) -> Color {
    hex.parse().unwrap()
}

#[test]
fn colors_are_hex_or_named_constants() {
    let palette = palette();
    assert_eq!(palette.color("#TooltipNumbers"), Some(color("bfd4fd")));
    assert_eq!(
        palette.color("#Numbers"),
        Some(color("bfd4fd")),
        "a constant may name a constant"
    );
    assert_eq!(palette.color("FFF800"), Some(color("fff800")));
    assert_eq!(
        palette.color("#Gradient"),
        Some(color("cbe8ff")),
        "a gradient shows its top colour"
    );
    assert_eq!(
        palette.color("#WithAlpha"),
        Some(color("ff8000")),
        "AARRGGBB keeps its colour"
    );
    assert_eq!(palette.color("#NoSuchColour"), None);
    assert_eq!(palette.color("#Loop"), None);
    assert_eq!(palette.color("#Decimal"), None);
    assert_eq!(
        palette.color("#Empty"),
        None,
        "a constant without a value is none"
    );
}

#[test]
fn a_style_shows_its_text_colour() {
    let palette = palette();
    assert_eq!(
        palette.style("StandardTooltipHeader"),
        Some(color("cbe8ff"))
    );
    assert_eq!(
        palette.style("StandardTooltipDetails"),
        Some(color("bfd4fd"))
    );
    assert_eq!(
        palette.style("Plain"),
        None,
        "a font of its name is no colour"
    );
    assert_eq!(palette.style("Missing"), None);
}

#[test]
fn a_color_shows_as_six_hex_digits() {
    let shown: Color = "BFD4FD".parse().unwrap();
    assert_eq!(shown.to_string(), "bfd4fd");
    // Six bytes, but not six digits: three two-byte letters; a sign Rust's own parser takes.
    for text in ["", "bfd4f", "bfd4fdd", "gfd4fd", "#bfd4fd", "ééé", "+fffff"] {
        assert!(text.parse::<Color>().is_err(), "{text:?}");
    }
}
