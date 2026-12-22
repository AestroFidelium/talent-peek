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

  // The streamer on the right team, with a quest picked that the hero's own widget follows,
  // and an active talent.
  chromie: {
    snapshot: {
      s: "playing",
      m: 5,
      p: [
        {
          n: "Player1", t: 1, h: "Alexstrasza", l: 14, k: 9, sk: 2, d: 2,
          tl: ["AlexstraszaLiveAndLetLiveGiftOfLife", "AlexstraszaSurgeOfVitalityAbundance"],
          x: [18240, 14210, 47120, 12011, 8850, 6120],
        },
        {
          n: "Player2", t: 1, h: "Tyrael", l: 14, k: 11, sk: 1, d: 3,
          tl: ["TyraelArdentRestoration"],
          q: [[1, 0, 29, 3, 0]],
          x: [16110, 18870, 0, 58120, 7240, 9311],
        },
        { n: "Player3", t: 1, h: "Guldan", l: 14, k: 8, sk: 4, d: 4, x: [42310, 38112, 0, 21450, 9040, 12873] },
        { n: "Player4", t: 1, h: "Dehaka", l: 14, k: 7, sk: 2, d: 3, x: [19870, 26430, 0, 49211, 15320, 17204] },
        { n: "Player5", t: 1, h: "Genji", l: 14, k: 10, sk: 7, d: 1, x: [36540, 12980, 0, 17640, 6410, 0] },
        {
          n: "Aestro", t: 2, a: "2-Hero-1-11700908", h: "Chromie", l: 13, k: 9, sk: 3, d: 2,
          tl: [
            "ChromieSandBlastOnceAgainTheFirstTime", "ChromieTimeTrapTimeTroubles",
            "ChromieSandBlastBronzeTalons", "ChromieHeroicAbilityTemporalLoop", "ChromieHereAndThere",
          ],
          x: [45120, 28930, 0, 14210, 8120, 0],
          q: [[1, 0, 20]],
        },
        {
          n: "Player6", t: 2, a: "2-Hero-1-11700908", h: "Varian", l: 13, k: 8, sk: 4, d: 4,
          tl: [
            "VarianLionsFangLionsMawQuest", "VarianTwinBladesOfFury", "VarianLionsFangLionheart",
            "VarianChargeWarbringer", "VarianShatteringThrow",
          ],
          x: [31240, 24310, 0, 38120, 9870, 11420],
          q: [[1, 0, 14]],
        },
        {
          n: "Player7", t: 2, h: "Nova", l: 13, k: 7, sk: 3, d: 3,
          tl: [
            "NovaMasteryLongshot", "NovaCovertMission", "NovaCombatStyleAntiArmorShells",
            "NovaHeroicAbilityPrecisionStrike", "NovaMasteryDoubleTap",
          ],
          x: [38760, 9120, 0, 12430, 6120, 0],
        },
        { n: "Player8", t: 2, h: "Ana", l: 13, k: 10, sk: 0, d: 2, x: [9870, 7650, 51230, 14310, 5240, 7120] },
        {
          n: "Player9", t: 2, h: "Thrall", l: 13, k: 9, sk: 3, d: 5,
          tl: [
            "ThrallEchooftheElements", "ThrallFrostwolfPack", "ThrallAncestralWrath",
            "ThrallHeroicAbilitySundering", "ThrallSpiritShield",
          ],
          x: [29870, 31240, 0, 42110, 10230, 24310],
        },
      ],
    },
  },

  // Every way a quest's progress looks, from a screenshot of the game's: done, done and
  // counting on, under way, just begun, endless, and one no save has told of yet.
  quests: {
    snapshot: {
      s: "playing",
      m: 0,
      p: [
        {
          n: "Aestro", t: 2, a: "2-Hero-1-11700908", h: "Hanzo", l: 23, k: 9, sk: 3, d: 2,
          tl: ["HanzoSimpleGeometry", "HanzoSerratedArrows"],
          q: [[1, 0, 20]],
        },
        { n: "Player1", t: 2, h: "Whitemane", l: 23, k: 8, sk: 1, d: 2, q: [[0, 0, 1, 1, 90, 2, 0, 3, 0]] },
        {
          n: "Player2", t: 2, h: "Crusader", l: 23, k: 8, sk: 1, d: 2,
          tl: ["CrusaderZealousGlare", "CrusaderMasteryPunishSubdue"],
          q: [[2, 0, 0]],
        },
        {
          n: "Player3", t: 2, h: "Chromie", l: 23, k: 8, sk: 1, d: 2,
          tl: ["ChromieDragonsBreathDeepBreathing", "ChromieTimeTrapTimeTroubles"],
          q: [[1, 0, 78]],
        },
        {
          n: "Player4", t: 2, h: "Murky", l: 23, k: 8, sk: 1, d: 2,
          tl: ["MurkyFishEye", "MurkySlimeTime"],
          q: [[0, 0, 400], [2, 0, 20]],
        },
        {
          n: "Player5", t: 1, h: "Tychus", l: 23, k: 8, sk: 1, d: 2,
          tl: ["TychusMasteryQuarterback", "TychusMasterAssassin"],
          q: [[2, 0, 15]],
        },
        { n: "Player6", t: 1, h: "Jaina", l: 23, k: 8, sk: 1, d: 2, q: [[0, 0, 17250.4]] },
        {
          n: "Player7", t: 1, h: "Xalatath", l: 23, k: 8, sk: 1, d: 2,
          tl: ["XalatathVoidAdept"],
          q: [[0, 0, 100, 5012, 3]],
        },
        {
          n: "Player8", t: 1, h: "Lucio", l: 23, k: 8, sk: 1, d: 2,
          tl: ["LucioWallRideAccelerando", "LucioSoundwaveSubwoofer"],
          q: [[2, 0, 0]],
        },
        {
          n: "Player9", t: 1, h: "Chen", l: 23, k: 8, sk: 1, d: 2,
          tl: ["ChenAccumulatingFlame", "ChenDeadlyStrike"],
          q: [[1, 0, 46]],
        },
      ],
    },
  },

  // The streamer in the Dragon Knight, twelve upgrades in.
  dragon: {
    snapshot: {
      s: "playing",
      m: 0,
      p: [
        {
          n: "Aestro", t: 1, a: "2-Hero-1-11700908", h: "Uther", l: 9, v: ["VehicleDragon", 12],
          tl: ["UtherMasteryWaveofLightHolyRadiance", "UtherHammerOfJusticePursuitOfJustice"],
        },
      ],
    },
  },

  // A widget that follows the Basic Attack, and a quest among the buffs.
  hanzo: {
    snapshot: {
      s: "playing",
      m: 0,
      p: [
        {
          n: "Aestro", t: 1, a: "2-Hero-1-11700908", h: "Hanzo", l: 5,
          tl: ["HanzoSimpleGeometry", "HanzoSerratedArrows"],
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
