//! A tiny game: a hero with two talents and the abilities its hero-select screen lists,
//! their buttons, strings and colours, in the shapes the extracted game has them; and, in
//! the extracted game, a second hero whose talents and quests cannot all be read.

use std::fs;
use std::path::Path;

use hots_data::data::GameData;
use hots_data::palette::Palette;
use hots_data::strings::GameStrings;

pub(crate) const CATALOG: &str = r#"<?xml version="1.0" encoding="us-ascii"?>
<Catalog>
  <const id="$BonusArmor" value="25"/>
  <CHero default="1">
    <Unit value="Hero##id##"/>
    <TalentTierArray Tier="1" Level="1"/>
    <TalentTierArray Tier="2" Level="4"/>
  </CHero>
  <CHero id="Seer">
    <TalentTreeArray Talent="SeerGrowingDread" Tier="1" Column="1"/>
    <TalentTreeArray Talent="SeerQuickWit" Tier="1" Column="2"/>
    <HeroAbilArray Abil="SeerBolt" Button="SeerBolt">
      <Flags index="ShowInHeroSelect" value="1"/>
      <Flags index="AffectedByCooldownReduction" value="1"/>
    </HeroAbilArray>
    <HeroAbilArray Abil="SeerBoltCancel" Button="SeerBolt"/>
    <HeroAbilArray Abil="SeerBlink" Button="SeerBlinkHeroSelect">
      <Flags index="ShowInHeroSelect" value="1"/>
    </HeroAbilArray>
    <HeroAbilArray Abil="SeerLeap" Button="SeerLeap">
      <Flags index="ShowInHeroSelect" value="1"/>
    </HeroAbilArray>
    <HeroAbilArray Abil="SeerNova" Button="SeerNova">
      <Flags index="ShowInHeroSelect" value="1"/>
      <Flags index="Heroic" value="1"/>
    </HeroAbilArray>
    <HeroAbilArray Abil="SeerWarp" Button="SeerWarp">
      <Flags index="ShowInHeroSelect" value="1"/>
      <Flags index="Heroic" value="1"/>
    </HeroAbilArray>
    <HeroAbilArray Button="SeerSight">
      <Flags index="ShowInHeroSelect" value="1"/>
      <Flags index="Trait" value="1"/>
    </HeroAbilArray>
    <HeroAbilArray Abil="SeerGlide" Button="SeerGlideShop">
      <Flags index="ShowInHeroSelect" value="1"/>
      <Flags index="MountReplacement" value="1"/>
    </HeroAbilArray>
    <HeroAbilArray Abil="SeerRage" Button="SeerRage">
      <Flags index="ShowInHeroSelect" value="1"/>
      <Flags index="Heroic" value="0"/>
    </HeroAbilArray>
    <LevelScalingArray>
      <Modifications>
        <Catalog value="Effect"/>
        <Entry value="SeerDreadDamage"/>
        <Field value="Amount"/>
        <Value value="0.040000"/>
      </Modifications>
      <Modifications>
        <Catalog value="Unit"/>
        <Entry value="HeroSeer"/>
        <Field value="LifeMax"/>
        <Value value="0.04"/>
      </Modifications>
    </LevelScalingArray>
  </CHero>
  <CEffectDamage id="SeerDreadDamage">
    <Amount value="85"/>
    <MultiplicativeModifierArray index="GrowingDread" Modifier="0.5"/>
  </CEffectDamage>
  <CBehaviorBuff id="SeerQuick">
    <Duration value="3.875"/>
  </CBehaviorBuff>
  <CTalent id="SeerGrowingDread">
    <Face value="SeerGrowingDreadButton"/>
    <Abil value="SeerLeap"/>
    <QuestData StackBehavior="SeerDreadQuestToken"/>
  </CTalent>
  <CTalent id="SeerQuickWit"><Face value="SeerQuickWitButton"/><Trait value="1"/></CTalent>
  <CTalent id="SeerNoButton"><Face value="Nowhere"/></CTalent>
  <CButton default="1">
    <Name value="Button/Name/##id##"/>
    <Tooltip value="Button/Tooltip/##id##"/>
    <SimpleDisplayText value="Button/SimpleDisplayText/##id##"/>
  </CButton>
  <CButton id="StormButtonParent">
    <TooltipVitalName index="Energy" value="UI/Tooltip/Abil/Mana"/>
  </CButton>
  <CButton id="StormButtonParentFury" parent="StormButtonParent">
    <TooltipVitalName index="Energy" value="UI/Tooltip/Abil/Fury"/>
  </CButton>
  <CUnit id="HeroSeer">
    <CardLayouts>
      <LayoutButtons Face="SeerBolt" Type="AbilCmd" AbilCmd="SeerBolt,Execute" Slot="Ability1"/>
      <LayoutButtons Face="SeerBlink" Type="AbilCmd" AbilCmd="SeerBlink,Execute" Slot="Ability2"/>
      <LayoutButtons Face="SeerLeap" Type="AbilCmd" AbilCmd="SeerLeap,Execute" Slot="Ability3"/>
      <LayoutButtons Face="SeerNova" Type="AbilCmd" AbilCmd="SeerNovaCharge,255" Slot="Cancel"/>
      <LayoutButtons Face="SeerNova" Type="AbilCmd" AbilCmd="SeerNova,Execute" Slot="Heroic"/>
      <LayoutButtons Face="SeerGlide" Type="AbilCmd" AbilCmd="SeerGlide,Execute" Slot="Mount"/>
      <LayoutButtons Type="Passive" Slot="Trait"/>
    </CardLayouts>
  </CUnit>
  <CAbilEffectTarget id="SeerBolt">
    <Cost><Vital index="Energy" value="45"/><Cooldown TimeUse="10"/></Cost>
  </CAbilEffectTarget>
  <CAbilEffectTarget id="SeerBlink">
    <Cost>
      <Charge><CountMax value="3"/><CountUse value="1"/><TimeUse value="9"/></Charge>
      <Cooldown TimeUse="0.0625"/>
    </Cost>
  </CAbilEffectTarget>
  <CAbilEffectInstant id="SeerLeap">
    <Cost><Vital index="Energy" value="20"/><Charge><CountMax value="1"/><TimeUse value="70"/></Charge></Cost>
  </CAbilEffectInstant>
  <CAbilEffectTarget id="SeerNovaParent">
    <Cost><Vital index="Energy" value="100"/><Cooldown TimeUse="80"/></Cost>
  </CAbilEffectTarget>
  <CAbilEffectTarget id="SeerNova" parent="SeerNovaParent"/>
  <CAbilEffectInstant id="SeerWarp"><Cost><Cooldown TimeUse="1"/></Cost></CAbilEffectInstant>
  <CAbilMorph id="SeerGlide"><Cost><Cooldown TimeUse="4"/></Cost></CAbilMorph>
  <CAbilEffectInstant id="SeerRage"><Cost><Cooldown TimeUse="12.5"/></Cost></CAbilEffectInstant>
  <CButton id="SeerBolt" parent="StormButtonParent">
    <Icon value="Assets\Textures\Storm_UI_Icon_Seer_Bolt.dds"/>
  </CButton>
  <CButton id="SeerBlinkHeroSelect" parent="StormButtonParent">
    <Icon value="Assets/Textures/storm_ui_icon_seer_blink.dds"/>
  </CButton>
  <CButton id="SeerLeap" parent="StormButtonParent">
    <TooltipVitalName index="Energy" value=""/>
  </CButton>
  <CButton id="SeerNova" parent="StormButtonParent">
    <TooltipCooldownOverrideText value="Button/TooltipCooldownOverrideText/SeerNova"/>
    <TooltipVitalOverrideText index="Energy" value="SeerNovaCost"/>
  </CButton>
  <CButton id="SeerWarp" parent="StormButtonParent"/>
  <CButton id="SeerSight" parent="StormButtonParent"/>
  <CButton id="SeerGlideShop" parent="StormButtonParent">
    <TooltipFlags index="ShowCooldown" value="0"/>
  </CButton>
  <CButton id="SeerRage" parent="StormButtonParentFury"/>
  <CButton id="SeerGrowingDreadButton" parent="StormButtonParent"/>
  <CButton id="SeerQuickWitButton" parent="StormButtonParent">
    <Tooltip value="Button/Tooltip/SeerQuickWitTalent"/>
  </CButton>
</Catalog>
"#;

pub(crate) const STRINGS: &str = "\u{FEFF}Button/Name/SeerGrowingDreadButton=Growing Dread
Button/Tooltip/SeerGrowingDreadButton=Increase Dread's damage by <c val=\"#TooltipNumbers\"><d ref=\"Effect,SeerDreadDamage,MultiplicativeModifierArray[GrowingDread].Modifier*100\"/>%</c>.<n/><n/><img path=\"@UI/StormTalentInTextQuestIcon\" alignment=\"uppermiddle\" color=\"B48E4C\" width=\"20\" height=\"22\"/><c val=\"#TooltipQuest\">Quest:</c> Dread deals <c val=\"#TooltipNumbers\"><d ref=\"Effect,SeerDreadDamage,Amount\"/></c> damage.
Button/SimpleDisplayText/SeerGrowingDreadButton=<c val=\"#TooltipQuest\">Quest:</c> Empower Dread
Button/Name/SeerQuickWitButton=Quick Wit
Button/Tooltip/SeerQuickWitTalent=Gain <d const=\"$BonusArmor\"/> Armor for <d ref=\"Behavior,SeerQuick,Duration\" precision=\"2\"/> seconds.
Button/Tooltip/SeerQuickWitButton=the button's own key, which its Tooltip field replaces
UI/Tooltip/Abil/Mana=<s val=\"StandardTooltipDetails\">Mana: %1</s>
UI/Tooltip/Abil/Fury=<s val=\"StandardTooltipDetails\">Fury: %1</s>
UI/AbilTooltipCooldown=Cooldown: %1 second
UI/AbilTooltipCooldownPlural=Cooldown: %1 seconds
e_gameUIStringCooldownColon=Cooldown:\x20
e_gameUIStringChargeCooldownColon=Charge Cooldown:\x20
Button/Name/SeerBolt=Dread Bolt
Button/Tooltip/SeerBolt=Deals <c val=\"#TooltipNumbers\"><d ref=\"Effect,SeerDreadDamage,Amount\"/></c> damage.
Button/Name/SeerBlinkHeroSelect=Blink
Button/Tooltip/SeerBlinkHeroSelect=Stores up to <d ref=\"Abil,SeerBlink,Cost.Charge.CountMax\"/> charges.
Button/Name/SeerLeap=Leap
Button/Tooltip/SeerLeap=Leaps.
Button/Name/SeerNova=Nova
Button/Tooltip/SeerNova=Explodes.
Button/TooltipCooldownOverrideText/SeerNova=<c val=\"#TooltipNumbers\"><d ref=\"Abil,SeerNova,Cost.Cooldown.TimeUse\"/> seconds</c>
SeerNovaCost=<d ref=\"Abil,SeerNova,Cost.Vital[Energy]/10\"/> per second
Button/Name/SeerWarp=Warp
Button/Tooltip/SeerWarp=Warps.
Button/Name/SeerSight=Sight
Button/Tooltip/SeerSight=Sees.
Button/Name/SeerGlideShop=Glide
Button/Tooltip/SeerGlideShop=Glides.
Button/Name/SeerRage=Rage
Button/Tooltip/SeerRage=Rages.
";

pub(crate) const STYLES: &str = r##"<?xml version="1.0" encoding="utf-8" standalone="yes"?>
<StyleFile>
  <Constant name="TooltipNumbers" val="bfd4fd"/>
  <Constant name="TooltipQuest" val="e4b800"/>
  <Constant name="Numbers" val="#TooltipNumbers"/>
  <Constant name="Loop" val="#Loop"/>
  <Constant name="Gradient" val="cbe8ff-ffffff"/>
  <Constant name="WithAlpha" val="80ff8000"/>
  <Constant name="Decimal" val="255,255,255"/>
  <Constant name="Empty"/>
  <Style name="StandardTooltipHeader" template="HeaderExtendedTemplate" textcolor="cbe8ff-ffffff"/>
  <Style name="StandardTooltipDetails" template="StandardTemplate" textcolor="#TooltipNumbers"/>
  <Style name="Plain" template="StandardTemplate"/>
  <Font name="Plain" val="Fonts\Font.otf"/>
</StyleFile>
"##;

pub(crate) fn data() -> GameData {
    let mut data = GameData::default();
    data.add_catalog(CATALOG).unwrap();
    data
}

pub(crate) fn strings() -> GameStrings {
    STRINGS.parse().unwrap()
}

pub(crate) fn palette() -> Palette {
    let mut palette = Palette::default();
    palette.add_styles(STYLES).unwrap();
    palette
}

pub(crate) fn write(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn catalog(body: &str) -> String {
    format!("<?xml version=\"1.0\" encoding=\"us-ascii\"?>\n<Catalog>{body}</Catalog>")
}

/// An extracted game: the core mod, the heroes' shared data and one hero's mod.
pub(crate) fn extracted(root: &Path) {
    write(
        root,
        "core.stormmod/base.stormdata/GameData.xml",
        "<Includes/>",
    );
    write(
        root,
        "core.stormmod/base.stormdata/GameData/EffectData.xml",
        &catalog(
            r#"<CEffectDamage id="Bolt"><Amount value="10"/><Period value="1"/></CEffectDamage>"#,
        ),
    );
    write(
        root,
        "core.stormmod/base.stormdata/UI/FontStyles.StormStyle",
        STYLES,
    );
    write(
        root,
        "core.stormmod/enus.stormdata/LocalizedData/GameStrings.txt",
        "UI/Core=core\n",
    );
    write(
        root,
        "heroesdata.stormmod/base.stormdata/GameData.xml",
        // The game's storage ignores case, and the lists do not keep to the files'.
        // A Catalog without a path names no file.
        r#"<Includes><Catalog path="GameData/heroes/seerdata.xml"/><Catalog path="GameData/Heroes/Gone.xml"/><Catalog/></Includes>"#,
    );
    write(
        root,
        "heroesdata.stormmod/base.stormdata/GameData/Heroes/SeerData.xml",
        CATALOG,
    );
    // On disk, but not in the mod's list: the game does not load it.
    write(
        root,
        "heroesdata.stormmod/base.stormdata/GameData/Heroes/Unused.xml",
        &catalog(r#"<CEffectDamage id="SeerDreadDamage"><Amount value="999"/></CEffectDamage>"#),
    );
    write(
        root,
        "heroesdata.stormmod/enus.stormdata/LocalizedData/GameStrings.txt",
        STRINGS,
    );
    // A mod without a list loads its catalogs' own files.
    write(
        root,
        "heromods/plain.stormmod/base.stormdata/GameData/EffectData.xml",
        &catalog(r#"<CEffectDamage id="Plain"><Amount value="7"/></CEffectDamage>"#),
    );
    write(
        root,
        "heromods/zeal.stormmod/base.stormdata/GameData.xml",
        r#"<Includes><Catalog path="GameData/ZealData.xml"/></Includes>"#,
    );
    write(
        root,
        "heromods/zeal.stormmod/base.stormdata/GameData/ZealData.xml",
        &catalog(
            r#"<CEffectDamage id="Bolt"><Amount value="30"/></CEffectDamage>
            <CHero id="Zeal">
              <TalentTreeArray Talent="ZealBroken" Tier="1" Column="1"/>
              <TalentTreeArray Talent="ZealMute" Tier="1" Column="2"/>
              <HeroAbilArray Button="ZealSilence">
                <Flags index="ShowInHeroSelect" value="1"/>
              </HeroAbilArray>
            </CHero>
            <CTalent id="ZealBroken"><Face value="ZealBrokenButton"/></CTalent>
            <CTalent id="ZealMute"><Face value="ZealMuteButton"/></CTalent>
            <CButton id="ZealBrokenButton"/>
            <CButton id="ZealMuteButton"/>
            <CButton id="ZealSilence"/>
            <CUnit id="HeroZeal">
              <BehaviorArray Link="ZealOath"/><BehaviorArray Link="ZealVow"/>
            </CUnit>
            <CBehaviorTokenCounter id="ZealOath">
              <BehaviorCategories index="Quest" value="1"/><Face value="ZealBrokenButton"/>
            </CBehaviorTokenCounter>
            <CBehaviorTokenCounter id="ZealVow">
              <BehaviorCategories index="Quest" value="1"/><Face value="ZealMuteButton"/>
            </CBehaviorTokenCounter>"#,
        ),
    );
    // A formula the game's data gets wrong, and a talent with no strings at all.
    write(
        root,
        "heromods/zeal.stormmod/enus.stormdata/LocalizedData/GameStrings.txt",
        "Button/Name/ZealBrokenButton=Broken\nButton/Tooltip/ZealBrokenButton=Deals <d ref=\"Effect,Bolt,Amount*\"/> damage.\n",
    );
}
