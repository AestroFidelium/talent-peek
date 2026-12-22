//! The quests a hero has from the start: the quest behaviors of its unit.

use hots_data::data::GameData;
use hots_data::hero::Hero;
use hots_data::quest::Quest;
use hots_data::strings::GameStrings;

use crate::game_support::palette;
use crate::plain_support::plain;

/// The shared entries: a quest token, a token that is none, and the default button.
const SHARED: &str = r###"
  <CHero default="1"><Unit value="Hero##id##"/></CHero>
  <CBehaviorTokenCounter default="1"><Face value="##id##"/></CBehaviorTokenCounter>
  <CBehaviorTokenCounter id="StormQuestToken"><BehaviorCategories index="Quest" value="1"/></CBehaviorTokenCounter>
  <CButton default="1">
    <Name value="Button/Name/##id##"/>
    <Tooltip value="Button/Tooltip/##id##"/>
    <SimpleDisplayText value="Button/SimpleDisplayText/##id##"/>
  </CButton>"###;

const STRINGS: &str = "Button/Name/AxeQuest=You Want Axe?
Button/Tooltip/AxeQuest=Axes thrown: ?
Button/SimpleDisplayText/AxeQuest=<img path=\"@UI/StormTalentInTextQuestIcon\"/>Throw axes.
Button/Name/HoardToken=Hoard
Button/Tooltip/HoardToken=Hoards.
Button/Name/ShellFace=Shell
Button/Tooltip/ShellFace=Shells.
";

fn quests(entries: &str) -> Vec<Quest> {
    let mut data = GameData::default();
    data.add_catalog(&format!("<Catalog>{SHARED}{entries}</Catalog>"))
        .unwrap();
    let hero = Hero::read(&data, "Axe").unwrap();
    let strings: GameStrings = STRINGS.parse().unwrap();
    hero.quests(&data)
        .unwrap()
        .iter()
        .map(|face| Quest::read(&data, &strings, &palette(), &hero, face).unwrap())
        .collect()
}

#[test]
fn a_quest_is_named_by_the_behavior_that_counts_it() {
    let quests = quests(
        r#"<CHero id="Axe"/>
           <CUnit id="HeroAxe">
             <BehaviorArray Link="AxeCounter"/>
             <BehaviorArray Link="AxePlainToken"/>
             <BehaviorArray Link="AxeGone"/>
             <BehaviorArray/>
           </CUnit>
           <CBehaviorTokenCounter id="AxeCounter"><BehaviorCategories index="Quest" value="1"/><Face value="AxeQuest"/></CBehaviorTokenCounter>
           <CBehaviorTokenCounter id="AxePlainToken"/>
           <CButton id="AxeQuest"><Icon value="Assets\Textures\storm_ui_icon_Axe.dds"/></CButton>"#,
    );
    assert_eq!(quests.len(), 1);
    assert_eq!(quests[0].id, "AxeQuest");
    assert_eq!(quests[0].name, "You Want Axe?");
    assert_eq!(quests[0].icon.as_deref(), Some("storm_ui_icon_axe"));
    // What the quest is, not the live count its tooltip holds.
    assert_eq!(plain(&quests[0].text.runs), "[quest]Throw axes.");
}

#[test]
fn every_unit_of_the_hero_brings_its_quests_once() {
    let names: Vec<String> = quests(
        r#"<CHero id="Axe"><Unit value="AxeController"/><AlternateUnitArray value="HeroOlga"/><AlternateUnitArray value="HeroErna"/><AlternateUnitArray/></CHero>
           <CUnit id="AxeController"/>
           <CUnit id="HeroOlga"><BehaviorArray Link="HoardToken"/></CUnit>
           <CUnit id="HeroErna"><BehaviorArray Link="HoardToken"/><BehaviorArray Link="ShellToken"/></CUnit>
           <CBehaviorTokenCounter id="HoardToken" parent="StormQuestToken"/>
           <CBehaviorTokenCounter id="ShellToken" parent="StormQuestToken"><Face value="ShellFace"/></CBehaviorTokenCounter>
           <CButton id="HoardToken"/>
           <CButton id="ShellFace"/>"#,
    )
    .into_iter()
    // Without a line of its own, a quest shows its tooltip.
    .map(|quest| format!("{}: {}", quest.name, plain(&quest.text.runs)))
    .collect();
    assert_eq!(names, ["Hoard: Hoards.", "Shell: Shells."]);
}

#[test]
fn a_quest_token_that_is_no_quest_is_left_out() {
    // Leoric's third swing counts on a quest token, but is no quest.
    assert!(
        quests(
            r#"<CHero id="Axe"/>
               <CUnit id="HeroAxe"><BehaviorArray Link="SwingToken"/></CUnit>
               <CBehaviorTokenCounter id="SwingToken" parent="StormQuestToken"><BehaviorCategories index="Quest" value="0"/></CBehaviorTokenCounter>"#
        )
        .is_empty()
    );
}

#[test]
fn a_quest_without_a_button_is_left_out() {
    assert!(
        quests(
            r#"<CHero id="Axe"/>
               <CUnit id="HeroAxe"><BehaviorArray Link="Faceless"/></CUnit>
               <CBehaviorBuff id="Faceless"><BehaviorCategories index="Quest" value="1"/></CBehaviorBuff>"#
        )
        .is_empty()
    );
}

#[test]
fn a_hero_whose_unit_is_not_in_the_data_has_no_quest() {
    assert!(quests(r#"<CHero id="Axe"/>"#).is_empty());
}
