use hots_data::strings::GameStrings;

#[test]
fn a_string_table_maps_keys_to_the_rest_of_their_line() {
    let strings: GameStrings = "\u{FEFF}Hero/Name/Seer=Seer\r\nUI/Equation=a=b\nnot a string\n\nHero/Name/Seer=Later Seer\n"
        .parse()
        .unwrap();
    assert_eq!(
        strings.get("Hero/Name/Seer"),
        Some("Later Seer"),
        "a later line wins"
    );
    assert_eq!(strings.get("UI/Equation"), Some("a=b"));
    assert_eq!(strings.get("not a string"), None);
    assert_eq!(strings.get(""), None);
}

#[test]
fn tables_add_up_the_later_overriding() {
    let mut strings: GameStrings = "A=1\nB=2".parse().unwrap();
    strings.extend("B=3\nC=4".parse::<GameStrings>().unwrap());
    assert_eq!(
        [strings.get("A"), strings.get("B"), strings.get("C")],
        [Some("1"), Some("3"), Some("4")]
    );
}
