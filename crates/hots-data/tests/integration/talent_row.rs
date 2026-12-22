//! What a talent's row in the game's talent panel shows besides its name: the short
//! description, and the hotkey frame at its right (the key of the ability the talent
//! belongs to, or its kind, with an upgrade arrow or a quest mark).

use std::fmt::Write as _;

use hots_data::data::GameData;
use hots_data::hero::Hero;
use hots_data::hotkey::{Hotkey, Label, Mark};
use hots_data::layout::Key;
use hots_data::palette::Palette;
use hots_data::strings::GameStrings;
use hots_data::talent::TalentText;
use hots_data::tooltip::Run;

const CATALOG: &str = r###"<Catalog>
  <CHero default="1"><Unit value="Hero##id##"/></CHero>
  <CHero id="Oracle">
    <HeroAbilArray Abil="OracleBolt" Button="OracleBolt">
      <Flags index="ShowInHeroSelect" value="1"/>
    </HeroAbilArray>
    <HeroAbilArray Abil="OracleLeap" Button="OracleLeap">
      <Flags index="ShowInHeroSelect" value="1"/>
    </HeroAbilArray>
    <HeroAbilArray Abil="OracleNova" Button="OracleNovaButton">
      <Flags index="ShowInHeroSelect" value="1"/>
      <Flags index="Heroic" value="1"/>
    </HeroAbilArray>
    <HeroAbilArray Abil="OracleSight" Button="OracleSight">
      <Flags index="ShowInHeroSelect" value="1"/>
      <Flags index="Trait" value="1"/>
    </HeroAbilArray>
  </CHero>
  <CUnit id="HeroOracle">
    <CardLayouts>
      <LayoutButtons Face="OracleBolt" Type="AbilCmd" AbilCmd="OracleBolt,Execute" Slot="Ability1"/>
      <LayoutButtons Face="OracleLeap" Type="AbilCmd" AbilCmd="OracleLeap,Execute" Slot="Ability3"/>
    </CardLayouts>
  </CUnit>
  <CButton default="1">
    <Name value="Button/Name/##id##"/>
    <Tooltip value="Button/Tooltip/##id##"/>
    <SimpleDisplayText value="Button/SimpleDisplayText/##id##"/>
  </CButton>
  <CTalent default="1"><Face value="##id##"/></CTalent>
  <CTalent id="OracleQuest">
    <Abil value="OracleLeap"/>
    <QuestData StackBehavior="OracleQuestToken" TargetCount="1"/>
  </CTalent>
  <CTalent id="OracleFocus"><Trait value="1"/></CTalent>
  <CTalent id="OracleSharp"><Abil value="OracleBolt"/></CTalent>
  <CTalent id="OracleFaith"><Trait value="1"/><Abil value="OracleBolt"/></CTalent>
  <CTalent id="OracleNova"><Abil value="OracleNova"/><Active value="1"/></CTalent>
  <CTalent id="OracleNovaEcho"><Abil value="OracleNova"/></CTalent>
  <CTalent id="OracleBarrier"><Abil value="OracleBarrier"/><Active value="1"/></CTalent>
  <CTalent id="OracleTough"/>
  <CTalent id="OracleClearSight"><Abil value="OracleSight"/></CTalent>
  <CTalent id="OracleLoneQuest"><QuestData StackBehavior="OracleLoneToken"/></CTalent>
  <CButton id="OracleQuest"/><CButton id="OracleFocus"/><CButton id="OracleSharp"/>
  <CButton id="OracleFaith"/>
  <CButton id="OracleNova"/><CButton id="OracleNovaEcho"/><CButton id="OracleBarrier"/>
  <CButton id="OracleTough"/><CButton id="OracleClearSight"/><CButton id="OracleLoneQuest"/>
  <CTalent id="OracleQuiet"><Face value="OracleQuietButton"/></CTalent>
  <CButton id="OracleQuietButton"><SimpleDisplayText value=""/></CButton>
</Catalog>"###;

const TALENTS: [&str; 10] = [
    "OracleQuest",
    "OracleFocus",
    "OracleSharp",
    "OracleFaith",
    "OracleNova",
    "OracleNovaEcho",
    "OracleBarrier",
    "OracleTough",
    "OracleClearSight",
    "OracleLoneQuest",
];

fn strings() -> GameStrings {
    let mut text = String::new();
    for id in TALENTS.iter().chain(&["OracleQuietButton"]) {
        writeln!(
            text,
            "Button/Name/{id}={id}\nButton/Tooltip/{id}=Does things."
        )
        .unwrap();
    }
    text.push_str(
        "Button/SimpleDisplayText/OracleQuest=<c val=\"#TooltipQuest\">Quest:</c> Empower Leap\n",
    );
    text.push_str("Button/SimpleDisplayText/OracleSharp=Sharper Bolt\n");
    text.parse().unwrap()
}

fn palette() -> Palette {
    let mut palette = Palette::default();
    palette
        .add_styles(r#"<StyleFile><Constant name="TooltipQuest" val="e4b800"/></StyleFile>"#)
        .unwrap();
    palette
}

fn read(talent: &str) -> TalentText {
    let mut data = GameData::default();
    data.add_catalog(CATALOG).unwrap();
    let hero = Hero::read(&data, "Oracle").unwrap();
    TalentText::read(&data, &strings(), &palette(), &hero, talent).unwrap()
}

#[test]
fn the_hotkey_names_the_ability_a_talent_belongs_to_or_its_kind() {
    let hotkey = |label, mark| Hotkey { label, mark };
    for (talent, expected) in [
        // A quest of an ability: the quest mark on the ability's key.
        ("OracleQuest", hotkey(Label::Key(Key::E), Some(Mark::Quest))),
        // An upgrade of the trait, or of an ability.
        ("OracleFocus", hotkey(Label::Trait, Some(Mark::Upgrade))),
        (
            "OracleSharp",
            hotkey(Label::Key(Key::Q), Some(Mark::Upgrade)),
        ),
        // One of the trait that names another ability is on that ability's key (Uther's
        // Armor of Faith).
        (
            "OracleFaith",
            hotkey(Label::Key(Key::Q), Some(Mark::Upgrade)),
        ),
        // The trait's own key reads Trait, as the hero-select screen names it.
        (
            "OracleClearSight",
            hotkey(Label::Trait, Some(Mark::Upgrade)),
        ),
        // A heroic is the ability itself; its upgrade is an upgrade.
        ("OracleNova", hotkey(Label::Heroic, None)),
        (
            "OracleNovaEcho",
            hotkey(Label::Key(Key::R), Some(Mark::Upgrade)),
        ),
        // A new ability on no key, and a talent of no ability.
        ("OracleBarrier", hotkey(Label::Active, None)),
        ("OracleTough", hotkey(Label::Passive, None)),
        ("OracleLoneQuest", hotkey(Label::Passive, Some(Mark::Quest))),
    ] {
        assert_eq!(read(talent).hotkey, expected, "{talent}");
    }
}

#[test]
fn a_label_reads_as_the_games_strings_write_it() {
    // UI/Heroic, UI/Trait, UI/Active, UI/Passive; a key is its letter.
    for (label, text) in [
        (Label::Key(Key::Q), "Q"),
        (Label::Heroic, "Heroic (R)"),
        (Label::Trait, "Trait"),
        (Label::Active, "Active"),
        (Label::Passive, "Passive"),
    ] {
        assert_eq!(label.as_str(), text);
    }
}

#[test]
fn a_talent_that_is_an_ability_names_it() {
    // The heroic the talent picks is the hero-select screen's ability, by its button.
    assert_eq!(
        read("OracleNova").ability.as_deref(),
        Some("OracleNovaButton")
    );
    for talent in [
        "OracleNovaEcho",
        "OracleSharp",
        "OracleBarrier",
        "OracleTough",
    ] {
        assert_eq!(read(talent).ability, None, "{talent}");
    }
}

#[test]
fn the_short_description_is_the_buttons_simple_display_text() {
    let quest = read("OracleQuest").short.unwrap();
    assert_eq!(
        quest.runs,
        [
            Run::Text {
                text: "Quest:".to_owned(),
                color: Some("e4b800".parse().unwrap()),
            },
            Run::Text {
                text: " Empower Leap".to_owned(),
                color: None,
            },
        ]
    );
    assert_eq!(
        read("OracleSharp").short.unwrap().runs,
        [Run::Text {
            text: "Sharper Bolt".to_owned(),
            color: None,
        }]
    );
    // No string for it, or no key at all: the row shows none.
    assert_eq!(read("OracleTough").short, None);
    assert_eq!(read("OracleQuiet").short, None);
}
