//! A hero's talent tree: its tiers, the levels they open at and what a talent requires.

use hots_data::data::{GameData, LookupError};
use hots_data::hero::{Hero, Tier, TreeTalent};

/// The class default's tiers, which a hero overrides by index (Chromie learns hers
/// earlier, Varian picks his heroic at level 4).
const TIERS: &str = r#"
  <CHero default="1">
    <TalentTierArray Tier="1" Level="1"/>
    <TalentTierArray Tier="2" Level="4"/>
    <TalentTierArray Tier="3" Level="10" ContainsHeroic="1"/>
  </CHero>"#;

fn data(hero: &str) -> GameData {
    let mut data = GameData::default();
    data.add_catalog(&format!("<Catalog>{TIERS}{hero}</Catalog>"))
        .unwrap();
    data
}

fn talent(id: &str, requires: &[&str]) -> TreeTalent {
    TreeTalent {
        id: id.to_owned(),
        requires: requires.iter().map(|&id| id.to_owned()).collect(),
    }
}

#[test]
fn a_tree_lists_its_tiers_with_their_levels_and_its_talents_by_column() {
    let data = data(
        r#"<CHero id="Oracle">
          <TalentTierArray index="1" Tier="2" Level="2"/>
          <TalentTreeArray Talent="OracleSight" Tier="1" Column="2"/>
          <TalentTreeArray Talent="OracleFocus" Tier="1" Column="1"/>
          <TalentTreeArray Talent="OracleNova" Tier="3" Column="1"/>
          <TalentTreeArray Talent="OracleWard" Tier="2" Column="1"/>
          <TalentTreeArray Talent="OracleStorm" Tier="3" Column="2">
            <PrerequisiteTalentArray value="OracleWard"/>
          </TalentTreeArray>
        </CHero>"#,
    );
    let hero = Hero::read(&data, "Oracle").unwrap();
    assert_eq!(
        hero.tree(),
        [
            Tier {
                level: 1,
                heroic: false,
                talents: [talent("OracleFocus", &[]), talent("OracleSight", &[])].into(),
            },
            Tier {
                level: 2,
                heroic: false,
                talents: [talent("OracleWard", &[])].into(),
            },
            Tier {
                level: 10,
                heroic: true,
                talents: [
                    talent("OracleNova", &[]),
                    talent("OracleStorm", &["OracleWard"])
                ]
                .into(),
            },
        ]
    );
    assert_eq!(
        hero.talents().collect::<Vec<_>>(),
        [
            "OracleFocus",
            "OracleSight",
            "OracleWard",
            "OracleNova",
            "OracleStorm"
        ]
    );
}

#[test]
fn a_tier_the_data_gives_no_level_opens_at_zero() {
    let data = data(
        r#"<CHero id="Oracle">
          <TalentTreeArray Talent="OracleLate" Tier="4" Column="1"/>
          <TalentTreeArray Talent="OracleLost" Column="1"/>
          <TalentTreeArray Talent="OracleOdd" Tier="first" Column="1"/>
        </CHero>"#,
    );
    let hero = Hero::read(&data, "Oracle").unwrap();
    // The entries without a tier are in none.
    assert_eq!(
        hero.tree(),
        [Tier {
            level: 0,
            heroic: false,
            talents: [talent("OracleLate", &[])].into(),
        }]
    );
}

#[test]
fn a_level_that_is_no_number_is_an_error() {
    let data = data(
        r#"<CHero id="Oracle">
          <TalentTierArray index="0" Tier="1" Level="one"/>
          <TalentTreeArray Talent="OracleFocus" Tier="1" Column="1"/>
        </CHero>"#,
    );
    assert_eq!(
        Hero::read(&data, "Oracle").unwrap_err(),
        LookupError::NotANumber("one".into())
    );
}
