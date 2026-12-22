// What a hero's own widget tells of: the round or odd-shaped one right of the portrait, over
// the health bar (the game's HeroSpecificUIArray, Location Status). Its layout names only
// behaviors and textures, so this table is written by hand, from those layouts.
//
// Each hero that has one, with the ids of what it follows: an ability (abilities.js), a
// talent (talents.js; the widget is there only while it is picked), "quest" for the quests
// the hero has from the start, or "attack" for the Basic Attack. Cho's is Gall's Shove. The
// widgets that only mark a health threshold on the health bar (Blaze, Muradin, Uther) are
// left out, and so is Gall's, a button that locks the camera. tools/extension-assets.py
// checks the ids.

export const STATUS = {
  Abathur: ["AbathurHeroicAbilityEvolveMonstrosity"],
  Alarak: ["AlarakSadismDummyUI"],
  Alexstrasza: ["AlexstraszaGiftOfLife"],
  Ana: ["AnaDynamicOptics"],
  Arthas: ["ArthasRuneTap"],
  Auriel: ["AurielBestowHope"],
  Butcher: ["ButcherFreshMeat"],
  Chen: ["ChenStagger"],
  Cho: ["GallShoveHotbar"],
  Chromie: ["ChromieSandBlastOnceAgainTheFirstTime"],
  DVa: ["DVaMechDefenseMatrix"],
  Deathwing: ["DeathwingAspectOfDeath"],
  Deckard: ["DeckardHealingPotion"],
  Dehaka: [
    "DehakaEssenceCollectionTalentTissueRegeneration",
    "DehakaEssenceCollectionTalentEnhancedAgility",
  ],
  DemonHunter: ["DemonHunterHatred"],
  Diablo: ["DiabloBlackSoulstone"],
  FaerieDragon: ["BrightwingSoothingMistCalmingMist"],
  Fenix: ["FenixShieldCapacitor"],
  Garrosh: ["GarroshArmorUp"],
  Genji: ["GenjiSwiftStrikeSteadyBlade"],
  Greymane: ["GreymaneInnerBeast"],
  Guldan: ["GuldanFelFlameRampantHellfire"],
  Hanzo: ["attack"],
  Hogger: ["HoggerRage"],
  Illidan: ["IllidanSweepingStrike"],
  Jaina: ["JainaTraitFrostbite"],
  Junkrat: ["JunkratSteelTrapGottaTrapEmAll"],
  KelThuzad: ["KelThuzadMasterOfTheColdDark"],
  Kerrigan: ["KerriganAssimilation"],
  L90ETC: ["L90ETCRockstar"],
  Leoric: ["LeoricUndyingTrait"],
  Lucio: ["LucioCrossfadeShop", "LucioWallRideShop"],
  Malfurion: ["MalfurionRegrowth"],
  Malthael: ["MalthaelNoOneCanStopDeath"],
  Medic: ["MedicHealingBeam"],
  Necromancer: ["NecromancerCursedStrikes"],
  NexusHunter: ["NexusHunterBloodRage"],
  Nova: ["NovaCombatStyleAntiArmorShells"],
  Ragnaros: ["RagnarosLivingMeteorMoltenPower"],
  Samuro: ["SamuroCriticalStrike"],
  Stukov: ["StukovHealingPathogen", "StukovWeightedPustule"],
  Tassadar: ["TassadarResonanceBeam"],
  Tinker: ["GazloweReduceReuseRecycleTrait"],
  Tracer: ["TracerReload"],
  Tychus: ["TychusMinigunActive"],
  Tyrael: ["TyraelArdentRestoration"],
  Valeera: ["ValeeraEviscerate"],
  Varian: ["VarianTwinBladesOfFury"],
  Whitemane: ["WhitemaneTraitZeal"],
  WitchDoctor: ["WitchDoctorVoodooRitualTrait"],
  Wizard: ["WizardPowerHungry"],
  Xalatath: ["XalatathVoidVolley"],
  Yrel: ["YrelVelensChosen"],
  Zeratul: ["ZeratulVorpalBladeHotbar"],
  Zuljin: ["quest"],
};
