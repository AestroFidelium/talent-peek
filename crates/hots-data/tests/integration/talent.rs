use hots_data::button::TextError;
use hots_data::data::GameData;
use hots_data::hero::Hero;
use hots_data::talent::TalentText;
use hots_data::tooltip::Run;

use crate::game_support::{data, palette, strings};

#[test]
fn a_hero_lists_its_talents_in_the_order_of_its_tree() {
    let hero = Hero::read(&data(), "Seer").unwrap();
    assert_eq!(
        hero.talents().collect::<Vec<_>>(),
        ["SeerGrowingDread", "SeerQuickWit"]
    );
    assert!(Hero::read(&data(), "Nobody").is_err());
}

#[test]
fn a_talent_reads_its_name_and_description_through_its_button() {
    let (data, strings, palette) = (data(), strings(), palette());
    let hero = Hero::read(&data, "Seer").unwrap();
    let dread = TalentText::read(&data, &strings, &palette, &hero, "SeerGrowingDread").unwrap();
    assert_eq!(dread.name, "Growing Dread");
    let text: String = dread
        .text
        .runs
        .iter()
        .map(|run| match run {
            Run::Text { text, .. } => text.as_str(),
            Run::QuestIcon => "[quest]",
        })
        .collect();
    assert_eq!(
        text,
        "Increase Dread's damage by 50%.\n\n[quest]Quest: Dread deals 85 (+4% per level) damage."
    );

    let wit = TalentText::read(&data, &strings, &palette, &hero, "SeerQuickWit").unwrap();
    assert_eq!(wit.name, "Quick Wit");
    assert_eq!(
        wit.text.runs,
        [Run::Text {
            text: "Gain 25 Armor for 3.88 seconds.".to_owned(),
            color: None
        }]
    );
}

#[test]
fn a_talent_without_its_strings_is_an_error() {
    let (data, strings, palette) = (data(), strings(), palette());
    let hero = Hero::read(&data, "Seer").unwrap();
    assert!(matches!(
        TalentText::read(&data, &strings, &palette, &hero, "SeerNoButton"),
        Err(TextError::Lookup(_))
    ));
    assert!(matches!(
        TalentText::read(&data, &strings, &palette, &hero, "NoSuchTalent"),
        Err(TextError::Lookup(_))
    ));
}

#[test]
fn a_talent_whose_button_has_no_name_is_an_error() {
    let mut data = GameData::default();
    data.add_catalog(
        r#"<Catalog>
          <CHero id="Mute"><TalentTreeArray Talent="MuteTalent" Tier="1" Column="1"/></CHero>
          <CTalent id="MuteTalent"><Face value="MuteButton"/></CTalent>
          <CButton id="MuteButton"/>
        </Catalog>"#,
    )
    .unwrap();
    let hero = Hero::read(&data, "Mute").unwrap();
    assert!(matches!(
        TalentText::read(&data, &strings(), &palette(), &hero, "MuteTalent"),
        Err(TextError::Unset { field: "Name", .. })
    ));
}
