// Sample matches in the snapshot format (crates/hots-live/src/snapshot.rs), for
// looking at the overlay without a running game: video_overlay.html#demo=<name>.
// Players are the owner's account and placeholders, never real players (CLAUDE.md).

export const DEMOS = {
  // What the game shows in Try mode a minute in: one hero, level 1, nothing picked.
  try: {
    sort: "heroDamage",
    snapshot: {
      s: "playing",
      m: 0,
      p: [{ n: "Aestro", t: 1, a: "2-Hero-1-11700908", h: "Orphea", l: 1 }],
    },
  },

  // Try mode again: a quest talent that Holy Radiance's tooltip tells of, a plain one, and
  // a tier open to pick in.
  uther: {
    snapshot: {
      s: "playing",
      m: 0,
      p: [
        {
          n: "Aestro", t: 1, a: "2-Hero-1-11700908", h: "Uther", l: 7,
          tl: ["UtherMasteryWaveofLightHolyRadiance", "UtherHammerOfJusticePursuitOfJustice"],
        },
      ],
    },
  },

  // A match fourteen minutes in.
  match: {
    snapshot: {
      s: "playing",
      m: 0,
      p: [
        {
          n: "Aestro", t: 1, a: "2-Hero-1-11700908", h: "Orphea", l: 14, k: 9, d: 2,
          tl: [
            "OrpheaGrowingNightmare", "OrpheaBackbiter", "OrpheaRavenousHunger",
            "OrpheaEternalFeast", "OrpheaDetermination",
          ],
          x: [31480, 24117, 0, 21980, 7110],
        },
        {
          n: "Player1", t: 1, h: "Muradin", l: 14, k: 7, d: 3,
          tl: [
            "MuradinCombatStyleThirdWind", "MuradinMasteryThunderburn",
            "MuradinStormboltPerfectStorm", "MuradinHeroicAbilityAvatar",
            "MuradinBronzebeardRage",
          ],
          x: [14250, 18774, 0, 48311, 6582],
        },
        {
          n: "Player2", t: 1, h: "LiLi", l: 14, k: 11, d: 1,
          tl: [
            "LiLiFreeDrinks", "LiLiMasteryBlindingWindSurgingWinds",
            "LiLiMasteryHealingBrewTheGoodStuff", "LiLiHeroicAbilityJugof1000Cups",
          ],
          x: [9120, 6031, 38452, 15880, 5210],
        },
        {
          n: "Player3", t: 1, h: "Jaina", l: 14, k: 10, d: 4,
          tl: [
            "JainaFrostboltWintersReach", "JainaFrostbiteArcaneIntellect",
            "JainaFrostboltIceLance", "JainaHeroicRingOfFrost", "JainaIcyVeins",
          ],
          x: [35620, 27455, 0, 19764, 6903],
        },
        {
          n: "Player4", t: 1, h: "Raynor", l: 14, k: 8, d: 2,
          tl: [
            "RaynorVeteranMarksman", "RaynorBasicAttackSustainingRounds",
            "RaynorPenetratingRoundHeavySlugs", "RaynorHeroicAbilityRaynorsRaiders",
            "RaynorInspireGiddyUp",
          ],
          x: [28311, 41207, 0, 17652, 11984],
        },
        {
          n: "Player5", t: 2, h: "Crusader", l: 13, k: 4, d: 3,
          tl: [
            "CrusaderPassiveDivineFortress", "CrusaderMasteryIronSkinHoldYourGround",
            "CrusaderMasteryCondemnConviction", "CrusaderHeroicAbilityBlessedShield",
            "CrusaderHolyFury",
          ],
          x: [11870, 21456, 0, 52127, 7345],
        },
        {
          n: "Player6", t: 2, h: "Malfurion", l: 13, k: 5, d: 2,
          tl: [
            "MalfurionMasteryVengefulRoots", "MalfurionCelestialAlignment",
            "MalfurionWildGrowthTalent", "MalfurionHeroicAbilityTranquility",
          ],
          x: [10544, 8120, 41233, 12987, 5022],
        },
        {
          n: "Player7", t: 2, h: "Kaelthas", l: 13, k: 6, d: 2,
          tl: [
            "KaelthasVerdantSpheresFelInfusion", "KaelthasGravityLapseEnergyRoil",
            "KaelthasLivingBombSunKingsFury", "KaelthasHeroicAbilityPhoenix",
            "KaelthasLivingBombPyromaniac",
          ],
          x: [37802, 33015, 0, 16218, 6127],
        },
        {
          n: "Player8", t: 2, h: "Zeratul", l: 13, k: 7, d: 5,
          tl: [
            "ZeratulShadowHunter", "ZeratulDarknessDescends", "ZeratulSeekerInTheDark",
            "ZeratulHeroicAbilityVoidPrison", "ZeratulShroudofAdun",
          ],
          x: [24690, 12884, 0, 22417, 5488],
        },
        {
          n: "Player9", t: 2, h: "DemonHunter", l: 13, k: 6, d: 4,
          tl: [
            "DemonHunterMultishotFireAtWill", "DemonHunterDeathDealer",
            "DemonHunterMasteryFrostShot", "DemonHunterHeroicAbilityStrafe",
            "DemonHunterMasterySiphoningArrow",
          ],
          x: [33105, 22769, 0, 18346, 9310],
        },
      ],
    },
  },
};
