//! The talents' texts a button appends to its tooltip (`TooltipAppender`).

use hots_data::ability::Ability;
use hots_data::appended::Appended;
use hots_data::data::GameData;
use hots_data::hero::Hero;
use hots_data::strings::GameStrings;

use crate::game_support::palette;

const STRINGS: &str = "Button/Name/SunBolt=Bolt
Button/Tooltip/SunBolt=Bolts.
";

/// A hero with the talents `SunFlare` and `SunHaze`, whose bolt's button holds `appenders`,
/// and the entries `rest`.
fn bolt(appenders: &str, rest: &str) -> Vec<Appended> {
    let mut data = GameData::default();
    data.add_catalog(&format!(
        r#"<Catalog>
          <CHero id="Sun">
            <Unit value="HeroSun"/>
            <TalentTreeArray Talent="SunFlare" Tier="1" Column="1"/>
            <TalentTreeArray Talent="SunHaze" Tier="1" Column="2"/>
            <HeroAbilArray Abil="SunBolt" Button="SunBolt"><Flags index="ShowInHeroSelect" value="1"/></HeroAbilArray>
          </CHero>
          <CAbilEffectTarget id="SunBolt"/>
          <CTalent id="SunFlare"><Face value="SunFlareTalent"/></CTalent>
          <CTalent id="SunHaze"><Face value="SunHazeTalent"/></CTalent>
          <CTalent id="MoonFlare"><Face value="SunFlareTalent"/></CTalent>
          <CButton default="1">
            <Name value="Button/Name/##id##"/>
            <Tooltip value="Button/Tooltip/##id##"/>
          </CButton>
          <CButton id="SunBolt">{appenders}</CButton>
          <CButton id="SunFlareTalent"/>
          <CButton id="SunHazeTalent"/>
          <CValidatorPlayerTalent id="HasFlare"><Find value="1"/><Value value="SunFlare"/></CValidatorPlayerTalent>
          <CValidatorPlayerTalent id="HasHaze"><Find value="1"/><Value value="SunHaze"/></CValidatorPlayerTalent>
          <CValidatorPlayerTalent id="HasNoHaze"><Value value="SunHaze"/></CValidatorPlayerTalent>
          <CValidatorPlayerTalent id="HasMoonFlare"><Find value="1"/><Value value="MoonFlare"/></CValidatorPlayerTalent>
          <CValidatorUnitCompareBehaviorCount id="IsReady"/>
          {rest}
        </Catalog>"#
    ))
    .unwrap();
    let hero = Hero::read(&data, "Sun").unwrap();
    let strings: GameStrings = STRINGS.parse().unwrap();
    Ability::read(&data, &strings, &palette(), &hero, &hero.abilities()[0])
        .unwrap()
        .appended
}

fn talents(ids: &[&str]) -> Appended {
    Appended {
        talents: ids.iter().map(|&id| id.to_owned()).collect(),
    }
}

#[test]
fn an_ability_appends_the_picked_talents_in_the_buttons_order() {
    assert_eq!(
        bolt(
            r#"<TooltipAppender Validator="HasHaze" Face="SunHazeTalent"/>
               <TooltipAppender Validator="HasFlare" Face="SunFlareTalent"/>"#,
            ""
        ),
        [talents(&["SunHaze"]), talents(&["SunFlare"])]
    );
}

#[test]
fn either_of_two_talents_can_bring_a_text() {
    assert_eq!(
        bolt(
            r#"<TooltipAppender Validator="Either" Face="SunFlareTalent"/>"#,
            r#"<CValidatorCombine default="1"><Type value="Or"/></CValidatorCombine>
               <CValidatorCombine id="Either"><CombineArray value="HasHaze"/><CombineArray value="HasFlare"/></CValidatorCombine>"#
        ),
        // The talent whose own text it is first.
        [talents(&["SunFlare", "SunHaze"])]
    );
}

#[test]
fn a_talent_is_enough_when_the_match_state_beside_it_is_unknown() {
    // Two texts that differ by what the match knows, not the data: one of them.
    assert_eq!(
        bolt(
            r#"<TooltipAppender Validator="FlareCharging" Text="Sun/Charging" Face="SunFlareTalent"/>
               <TooltipAppender Validator="FlareReady" Text="Sun/Ready" Face="SunFlareTalent"/>"#,
            r#"<CValidatorCombine id="FlareCharging"><Type value="And"/><CombineArray value="HasFlare"/><CombineArray value="HasNoHaze"/></CValidatorCombine>
               <CValidatorCombine id="FlareReady"><Type value="And"/><CombineArray value="IsReady"/><CombineArray value="HasFlare"/></CValidatorCombine>"#
        ),
        [talents(&["SunFlare"])]
    );
}

#[test]
fn what_is_no_text_of_a_talent_that_brings_it_is_left_out() {
    assert_eq!(
        bolt(
            r#"<TooltipAppender Validator="HasMoonFlare" Face="SunFlareTalent"/>
               <TooltipAppender Validator="HasNoHaze" Face="SunHazeTalent"/>
               <TooltipAppender Validator="IsReady" Face="SunHazeTalent"/>
               <TooltipAppender Validator="NoSuchValidator" Face="SunHazeTalent"/>
               <TooltipAppender Validator="HasHaze" Text="Sun/OnlyText"/>
               <TooltipAppender Validator="HasHaze" Face="SunFlareTalent"/>
               <TooltipAppender Face="SunHazeTalent"/>
               <TooltipAppender Validator="Circle" Face="SunHazeTalent"/>"#,
            r#"<CValidatorCombine id="Circle"><CombineArray value="Circle"/><CombineArray value="Circle"/></CValidatorCombine>"#
        ),
        []
    );
}

#[test]
fn the_buttons_on_the_command_card_say_what_is_appended() {
    // The hero-select screen's button is not the one the match shows: Tracer's Blink.
    assert_eq!(
        bolt(
            "",
            r#"<CUnit id="HeroSun"><CardLayouts>
                 <LayoutButtons Face="SunBoltCard" Type="AbilCmd" AbilCmd="SunBolt,Execute" Slot="Ability1"/>
               </CardLayouts></CUnit>
               <CButton id="SunBoltCard"><TooltipAppender Validator="HasFlare" Face="SunFlareTalent"/></CButton>"#
        ),
        [talents(&["SunFlare"])]
    );
}
