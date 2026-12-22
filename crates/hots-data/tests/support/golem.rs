//! A map's mod with a vehicle, in the shapes the extracted game has them: the golem's
//! command card, its abilities, buttons and strings, and the upgrade the map gives it.

use hots_data::data::GameData;
use hots_data::strings::GameStrings;

use crate::game_support;

/// `Golem` is what the tests call the vehicle's unit: the program knows the game's own.
pub(crate) const CATALOG: &str = r#"<Catalog>
  <CUnit id="Golem">
    <CardLayouts>
      <LayoutButtons Face="GolemSmash" Type="AbilCmd" AbilCmd="GolemSmash,Execute" Slot="Ability1"/>
      <LayoutButtons Face="GolemRoarStop" Type="AbilCmd" AbilCmd="GolemRoarStop,Execute" Slot="Ability2"/>
      <LayoutButtons Face="GolemRoar" Type="AbilCmd" AbilCmd="GolemRoar,Execute" Slot="Ability2"/>
      <LayoutButtons Face="GolemHide" Type="Passive" Slot="Heroic"/>
      <LayoutButtons Face="GolemLeave" Type="AbilCmd" AbilCmd="GolemLeave,Execute" Slot="Trait"/>
      <LayoutButtons Face="GolemFly" Type="AbilCmd" AbilCmd="GolemFly,Execute" Slot="Mount"/>
      <LayoutButtons Face="Stop" Type="AbilCmd" AbilCmd="GolemSmash,Stop" Slot="Stop"/>
    </CardLayouts>
  </CUnit>
  <CUnit id="Golem"><Sight value="12"/></CUnit>
  <CUnit id="Statue"/>
  <CUpgrade id="GolemUpgrade">
    <EffectArray Reference="Effect,GolemSmashDamage,Amount" Value="12"/>
    <EffectArray Reference="Effect,GolemBurnDamage,Amount" Value="0.5"/>
    <EffectArray Operation="Set" Reference="Effect,GolemBurnDamage,Period" Value="9"/>
    <EffectArray Reference="GameUI,Dflt,Color" Value="1"/>
    <EffectArray Reference="Effect,GolemSmashDamage,Name" Value="Stronger"/>
    <EffectArray Value="1"/>
  </CUpgrade>
  <CEffectDamage id="GolemSmashDamage"><Amount value="150"/></CEffectDamage>
  <CEffectDamage id="GolemBurnDamage"><Amount value="10"/><Period value="0.5"/></CEffectDamage>
  <CAbilEffectTarget id="GolemSmash"><Cost><Cooldown TimeUse="6"/></Cost></CAbilEffectTarget>
  <CAbilEffectTarget id="GolemRoar"/>
  <CAbilEffectTarget id="GolemRoarStop"/>
  <CAbilEffectInstant id="GolemLeave"/>
  <CButton id="GolemSmash"><Icon value="Assets\Textures\golem_smash.dds"/></CButton>
  <CButton id="GolemRoar"/>
  <CButton id="GolemRoarStop"/>
  <CButton id="GolemHide"/>
  <CButton id="GolemLeave"/>
</Catalog>"#;

pub(crate) const STRINGS: &str = "Button/Name/GolemSmash=Smash
Button/Tooltip/GolemSmash=Deals <d ref=\"Effect,GolemSmashDamage,Amount\"/> damage.
Button/Name/GolemRoar=Roar
Button/Tooltip/GolemRoar=Burns for <d ref=\"Effect,GolemBurnDamage,Amount*3\" precision=\"1\"/>.
Button/Name/GolemRoarStop=Stop Roaring
Button/Tooltip/GolemRoarStop=Stops.
Button/Name/GolemHide=Stone Hide
Button/Tooltip/GolemHide=Takes less damage.
Button/Name/GolemLeave=Leave
Button/Tooltip/GolemLeave=Leaves.
";

/// The tiny game with the golem's map.
pub(crate) fn data() -> GameData {
    let mut data = game_support::data();
    data.add_catalog(CATALOG).unwrap();
    data
}

pub(crate) fn strings() -> GameStrings {
    let mut strings = game_support::strings();
    strings.extend(STRINGS.parse::<GameStrings>().unwrap());
    strings
}
