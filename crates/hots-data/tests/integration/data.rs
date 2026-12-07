use hots_data::catalog::Catalog;
use hots_data::data::{CatalogFileError, GameData, LookupError};
use hots_data::formula::DataRef;

const BASE: &str = r#"<?xml version="1.0" encoding="us-ascii"?>
<Catalog>
  <const id="$Base" value="80"/>
  <const id="$Doubled" value="*($Base 2)" evaluateAsExpression="1"/>
  <const id="$Loop" value="+($Loop 1)" evaluateAsExpression="1"/>
  <const id="$Empty"/>
  <CEffectDamage default="1">
    <AttributeFactor index="Heroic" value="0.25"/>
  </CEffectDamage>
  <CEffectDamage id="StormSpell" default="1">
    <Amount value="10"/>
    <ResponseFlags index="Acquire" value="1"/>
  </CEffectDamage>
  <CEffectDamage id="Bolt" parent="StormSpell">
    <Amount value="85">
      <AccumulatorArray value="BoltAccumulator"/>
    </Amount>
    <MultiplicativeModifierArray index="0" Modifier="0.15" Crit="1"/>
    <MultiplicativeModifierArray index="Nightmare" Validator="HasNightmare" Modifier="0.5"/>
    <VitalFractionMax index="Life" value="0.08"/>
    <Kind value="Ranged"/>
  </CEffectDamage>
  <CEffectCreatePersistent id="Tranquility">
    <PeriodCount value="16"/>
    <PeriodicPeriodArray value="0.5"/>
    <PeriodicPeriodArray value="0.25"/>
  </CEffectCreatePersistent>
  <CAbilEffectTarget id="Horrify">
    <Cost>
      <Vital index="Energy" value="90"/>
      <Cooldown TimeUse="80"/>
    </Cost>
  </CAbilEffectTarget>
  <CSound id="BoltSound"/>
  <CTalent id="Barricade">
    <AbilityModificationArray>
      <Modifications><Value value="1.000000"/></Modifications>
      <Modifications><Value value="-4.000000"/></Modifications>
    </AbilityModificationArray>
  </CTalent>
  <CBehaviorBuff id="Slow">
    <Modification><UnifiedMoveSpeedFactor value="-$Base"/></Modification>
    <Duration value="$Doubled"/>
    <Period value="$Loop"/>
  </CBehaviorBuff>
  <CButton default="1">
    <Name value="Button/Name/##id##"/>
    <Tooltip value="Button/Tooltip/##id##"/>
  </CButton>
  <CButton id="BoltTalent" parent="TalentParent">
    <Tooltip value="Button/Tooltip/##id##Changed"/>
  </CButton>
  <CButton id="TalentParent"/>
  <CEffectDamage id="Ping" parent="Pong"/>
  <CEffectDamage id="Pong" parent="Ping"/>
  <CEffectDamage id="Orphan" parent="Nowhere"/>
</Catalog>
"#;

/// A later mod that redefines one field of an entry.
const PATCH: &str =
    r#"<Catalog><CEffectDamage id="Bolt"><Amount value="90"/></CEffectDamage></Catalog>"#;

fn data() -> GameData {
    let mut data = GameData::default();
    data.add_catalog(BASE).unwrap();
    data
}

fn number(data: &GameData, field: &str) -> Result<f64, LookupError> {
    data.number(&field.parse::<DataRef>().unwrap())
}

fn assert_number(data: &GameData, field: &str, expected: f64) {
    let value = number(data, field).unwrap();
    assert!(
        (value - expected).abs() < 1e-9,
        "{field} = {value}, not {expected}"
    );
}

#[test]
fn a_field_is_read_from_the_entry_its_parents_and_its_class_default() {
    let data = data();
    assert_number(&data, "Effect,Bolt,Amount", 85.0);
    assert_number(&data, "Effect,Bolt,ResponseFlags[Acquire]", 1.0);
    assert_number(&data, "Effect,StormSpell,Amount", 10.0);
    assert_number(&data, "Effect,Bolt,AttributeFactor[Heroic]", 0.25);
}

#[test]
fn a_later_definition_overrides_only_the_fields_it_sets() {
    let mut data = data();
    data.add_catalog(PATCH).unwrap();
    assert_number(&data, "Effect,Bolt,Amount", 90.0);
    assert_number(
        &data,
        "Effect,Bolt,MultiplicativeModifierArray[Nightmare].Modifier",
        0.5,
    );
}

#[test]
fn arrays_are_indexed_by_name_by_position_and_vitals_by_number() {
    let data = data();
    assert_number(
        &data,
        "Effect,Bolt,MultiplicativeModifierArray[Nightmare].Modifier",
        0.5,
    );
    assert_number(
        &data,
        "Effect,Bolt,MultiplicativeModifierArray[0].Modifier",
        0.15,
    );
    assert_number(&data, "Effect,Bolt,VitalFractionMax[Life]", 0.08);
    // Vitals are Life, Shields, Energy.
    assert_number(&data, "Effect,Bolt,VitalFractionMax[0]", 0.08);
    assert_number(&data, "Effect,Bolt,VitalFractionMax[2]", 0.0);
    assert_number(&data, "Effect,Tranquility,PeriodicPeriodArray[1]", 0.25);
    assert_number(&data, "Effect,Tranquility,PeriodicPeriodArray[0]", 0.5);
    assert_number(&data, "Effect,Tranquility,PeriodicPeriodArray", 0.5);
    assert_number(&data, "Effect,Tranquility,PeriodicPeriodArray[2]", 0.0);
    assert_number(
        &data,
        "Talent,Barricade,AbilityModificationArray[0].Modifications[1].Value",
        -4.0,
    );
}

#[test]
fn nested_fields_may_be_elements_or_attributes() {
    let data = data();
    assert_number(&data, "Abil,Horrify,Cost.Vital[Energy]", 90.0);
    assert_number(&data, "Abil,Horrify,Cost.Cooldown.TimeUse", 80.0);
    assert_number(&data, "Abil,Horrify,Cost[0].Cooldown.TimeUse", 80.0);
}

#[test]
fn a_field_the_data_leaves_unset_holds_zero() {
    let data = data();
    assert_number(&data, "Effect,Bolt,Radius", 0.0);
    assert_number(
        &data,
        "Effect,Bolt,MultiplicativeModifierArray[Missing].Modifier",
        0.0,
    );
}

#[test]
fn values_may_name_constants() {
    let data = data();
    assert_number(
        &data,
        "Behavior,Slow,Modification.UnifiedMoveSpeedFactor",
        -80.0,
    );
    assert_number(&data, "Behavior,Slow,Duration", 160.0);
    assert_eq!(data.constant("$Doubled"), Ok(160.0));
    assert!(matches!(
        data.constant("$Nope"),
        Err(LookupError::UnknownConstant(_))
    ));
    assert!(
        matches!(
            data.constant("$Empty"),
            Err(LookupError::UnknownConstant(_))
        ),
        "a constant without a value is none"
    );
    assert_eq!(
        number(&data, "Behavior,Slow,Period"),
        Err(LookupError::TooDeep)
    );
}

#[test]
fn what_cannot_be_read_is_an_error() {
    let data = data();
    assert!(matches!(
        number(&data, "Effect,Nope,Amount"),
        Err(LookupError::UnknownEntry { .. })
    ));
    assert!(matches!(
        number(&data, "Effect,Ping,Amount"),
        Err(LookupError::ParentCycle { .. })
    ));
    assert!(matches!(
        number(&data, "Effect,Orphan,Amount"),
        Err(LookupError::UnknownEntry { .. })
    ));
    assert!(matches!(
        number(&data, "Effect,Bolt,Kind"),
        Err(LookupError::NotANumber(_))
    ));
    assert!(
        GameData::default()
            .add_catalog("<Catalog><CEffect id=\"x\"></Catalog>")
            .is_err()
    );
}

#[test]
fn text_fields_name_their_entry_where_the_data_says_id() {
    let data = data();
    let text = |id: &str, field: &str| {
        data.text(Catalog::Button, id, &field.parse().unwrap())
            .unwrap()
    };
    assert_eq!(
        text("BoltTalent", "Name").as_deref(),
        Some("Button/Name/BoltTalent")
    );
    assert_eq!(
        text("BoltTalent", "Tooltip").as_deref(),
        Some("Button/Tooltip/BoltTalentChanged")
    );
    assert_eq!(
        text("TalentParent", "Tooltip").as_deref(),
        Some("Button/Tooltip/TalentParent")
    );
    assert_eq!(text("BoltTalent", "Icon"), None);
}

#[test]
fn a_catalog_lists_its_entries() {
    let data = data();
    let mut abilities: Vec<_> = data.ids(Catalog::Abil).collect();
    abilities.sort_unstable();
    assert_eq!(abilities, ["Horrify"]);
    assert!(
        data.ids(Catalog::Effect).any(|id| id == "StormSpell"),
        "templates are entries too"
    );
    assert_eq!(data.ids(Catalog::Weapon).count(), 0);
    assert!(
        Catalog::ALL
            .into_iter()
            .all(|catalog| data.ids(catalog).all(|id| id != "BoltSound")),
        "a class no text needs is not read"
    );
}

#[test]
fn an_entry_without_an_id_is_only_ever_a_default() {
    let mut data = GameData::default();
    data.add_catalog(
        r#"<Catalog><CEffectDamage><Amount value="5"/></CEffectDamage><CEffectDamage id="Bolt"/></Catalog>"#,
    )
    .unwrap();
    assert_eq!(data.ids(Catalog::Effect).collect::<Vec<_>>(), ["Bolt"]);
    assert_number(&data, "Effect,Bolt,Amount", 0.0);
}

#[test]
fn elements_nested_deeper_than_any_game_file_are_refused() {
    let deep = format!(
        "<Catalog><CEffectDamage id=\"Bolt\">{}{}</CEffectDamage></Catalog>",
        "<a>".repeat(200),
        "</a>".repeat(200)
    );
    assert!(matches!(
        GameData::default().add_catalog(&deep),
        Err(CatalogFileError::TooDeep)
    ));
}
