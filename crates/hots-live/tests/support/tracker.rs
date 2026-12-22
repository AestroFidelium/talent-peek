//! Tracker streams (`replay.tracker.events`) built from named events, in the shape the
//! game writes them, and the events a correct decoder takes from them.

use bolero::{Driver, TypeGenerator, ValueGenerator};
use hots_live::player::{PlayerId, Team};
use hots_live::toon::ToonHandle;
use hots_live::tracker::{GameLoop, TrackerEvent, UnitEvent, UnitTag, Vehicle};

use crate::ids_support::{AnyPlayer, ToonParts};
use crate::versioned_support::Node;

/// `SUnitBornEvent`.
const UNIT_BORN: i64 = 1;
/// `SUnitDiedEvent`.
const UNIT_DIED: i64 = 2;
/// `SUnitOwnerChangeEvent`.
const UNIT_OWNER_CHANGE: i64 = 3;
/// `SUpgradeEvent`.
const UPGRADE: i64 = 5;
/// `SStatGameEvent`: a named event with string, integer and fixed-point data.
const STAT_EVENT: i64 = 10;
/// `SScoreResultEvent`: the end-of-match scoreboard.
const SCORE_RESULT: i64 = 11;

/// Hero units as `PlayerSpawned` names them.
const HEROES: &[&str] = &["HeroMuradin", "HeroBarbarian", "HeroXalatath", "HeroLiMing"];
/// Talents as `TalentChosen` names them.
const TALENTS: &[&str] = &[
    "MuradinGiveEmTheAxeExecutioner60DamageBonus",
    "BarbarianFuriousBlow",
    "GenericTalentHardenedShield",
    "TyrandeTrueshotAura",
];
/// Stat events this crate does not follow.
const OTHER_STATS: &[&str] = &[
    "RegenGlobePickedUp",
    "PeriodicXPBreakdown",
    "JungleCampCapture",
];

/// Units and upgrades this crate does not follow.
const OTHER_UNITS: &[&str] = &["FootmanMinion", "TownTownHallL2", "VehicleDragonStatue"];
const OTHER_UPGRADES: &[&str] = &["NovaSnipeMasterDamageUpgrade", "VehicleDragon", ""];

/// A unit's index and recycle count: one of a few, so events often meet the units they
/// name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
pub(crate) struct AnyUnit {
    #[generator(0u32..=3)]
    index: u32,
    #[generator(1u32..=2)]
    recycle: u32,
}

impl AnyUnit {
    pub(crate) fn tag(self) -> UnitTag {
        UnitTag::new(self.index, self.recycle)
    }

    fn fields(self) -> Vec<(i64, Node)> {
        vec![
            (0, Node::Vint(i64::from(self.index))),
            (1, Node::Vint(i64::from(self.recycle))),
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum AnyVehicle {
    Dragon,
    Pilot,
    Gunner,
}

impl AnyVehicle {
    pub(crate) fn vehicle(self) -> Vehicle {
        match self {
            Self::Dragon => Vehicle::DragonKnight,
            Self::Pilot => Vehicle::TriglavPilot,
            Self::Gunner => Vehicle::TriglavGunner,
        }
    }

    /// The unit's type, as the game names it.
    pub(crate) fn unit(self) -> &'static str {
        match self {
            Self::Dragon => "VehicleDragon",
            Self::Pilot => "VolskayaVehicle",
            Self::Gunner => "VolskayaVehicleGunner",
        }
    }
}

/// Who owns a unit, or killed it.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum Owner {
    Player(AnyPlayer),
    /// Player 0: the map.
    Neutral,
}

impl Owner {
    pub(crate) fn player(self) -> Option<PlayerId> {
        match self {
            Self::Player(player) => Some(player.0),
            Self::Neutral => None,
        }
    }

    fn node(self) -> Node {
        Node::Vint(self.player().map_or(0, |player| i64::from(player.get())))
    }
}

/// One event of a tracker stream.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) enum StreamEvent {
    PlayerInit {
        player: AnyPlayer,
        #[generator(1i64..=2)]
        team: i64,
        /// `None`: a handle that is no account (as for a computer player).
        toon: Option<ToonParts>,
    },
    PlayerSpawned {
        player: AnyPlayer,
        #[generator(0usize..HEROES.len())]
        hero: usize,
    },
    TalentChosen {
        player: AnyPlayer,
        #[generator(0usize..TALENTS.len())]
        talent: usize,
    },
    LevelUp {
        player: AnyPlayer,
        #[generator(1u8..=30)]
        level: u8,
    },
    PlayerDeath {
        victim: AnyPlayer,
        /// In stream order; the same killer may be listed twice.
        #[generator(bolero::produce::<Vec<AnyPlayer>>().with().len(0usize..=6))]
        killers: Vec<AnyPlayer>,
    },
    /// A hero's unit appears; the map's own (as in a brawl) is no player's.
    HeroBorn {
        unit: AnyUnit,
        owner: Owner,
        #[generator(0usize..HEROES.len())]
        hero: usize,
    },
    VehicleBorn {
        unit: AnyUnit,
        owner: Owner,
        vehicle: AnyVehicle,
    },
    OtherBorn {
        unit: AnyUnit,
        owner: Owner,
        #[generator(0usize..OTHER_UNITS.len())]
        kind: usize,
    },
    UnitDied {
        unit: AnyUnit,
        /// `None`: it went without a killer.
        killer: Option<Owner>,
    },
    OwnerChanged {
        unit: AnyUnit,
        owner: Owner,
    },
    VehicleUpgraded {
        player: AnyPlayer,
        vehicle: AnyVehicle,
        count: u8,
    },
    OtherUpgrade {
        player: AnyPlayer,
        #[generator(0usize..OTHER_UPGRADES.len())]
        name: usize,
    },
    /// The scoreboard, at the end or mid-match.
    ScoreResult {
        when: Scoreboard,
        /// Each player's level, as the scoreboard lists them.
        #[generator(bolero::produce::<Vec<u8>>().with().len(1usize..=10).values(1u8..=30))]
        levels: Vec<u8>,
    },
    /// A stat event this crate does not follow.
    OtherStat {
        #[generator(0usize..OTHER_STATS.len())]
        name: usize,
        player: AnyPlayer,
    },
    /// An event of another kind (unit type change, unit positions, …).
    Other {
        #[generator(UPGRADE + 1..STAT_EVENT)]
        id: i64,
        payload: i64,
    },
}

/// When the game writes the scoreboard.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum Scoreboard {
    /// As the match ends: the levels are filled in.
    MatchOver,
    /// Mid-match: every level is still 0.
    MidMatch,
}

/// The scoreboard: `{0: [column: {0: name, 1: [slot: [{0: value, 1: time}]]}]}`, with
/// a column of takedowns and one of levels, and the unused slots empty.
fn scoreboard(when: Scoreboard, levels: &[u8]) -> Node {
    let column = |name: &str, values: Vec<i64>| {
        let mut slots: Vec<Node> = values
            .into_iter()
            .map(|value| {
                Node::Array(vec![Node::Struct(vec![
                    (0, Node::Vint(value)),
                    (1, Node::Vint(0)),
                ])])
            })
            .collect();
        slots.resize(16, Node::Array(vec![]));
        Node::Struct(vec![(0, text(name)), (1, Node::Array(slots))])
    };
    let levels = levels.iter().map(|&level| match when {
        Scoreboard::MatchOver => i64::from(level),
        Scoreboard::MidMatch => 0,
    });
    Node::Struct(vec![(
        0,
        Node::Array(vec![
            column("Takedowns", levels.clone().map(|_| 3).collect()),
            column("Level", levels.collect()),
        ]),
    )])
}

/// An event and the game loops since the one before it.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct Timed {
    #[generator(0u32..=500)]
    pub(crate) delta: u32,
    pub(crate) event: StreamEvent,
}

/// A tracker stream: its events in order.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct TrackerScenario {
    #[generator(bolero::produce::<Vec<Timed>>().with().len(0usize..=12))]
    pub(crate) events: Vec<Timed>,
}

fn entries(pairs: Vec<(&str, Node)>) -> Node {
    if pairs.is_empty() {
        return Node::Optional(None);
    }
    Node::Optional(Some(Box::new(Node::Array(
        pairs
            .into_iter()
            .map(|(key, value)| {
                Node::Struct(vec![
                    (
                        0,
                        Node::Struct(vec![(0, Node::Blob(key.as_bytes().to_vec()))]),
                    ),
                    (1, value),
                ])
            })
            .collect(),
    ))))
}

fn text(text: &str) -> Node {
    Node::Blob(text.as_bytes().to_vec())
}

fn id(player: AnyPlayer) -> Node {
    Node::Vint(i64::from(player.0.get()))
}

/// A stat event: its name, string data and integer data.
fn stat(name: &str, strings: Vec<(&str, Node)>, ints: Vec<(&str, Node)>) -> (i64, Node) {
    let body = Node::Struct(vec![
        (0, text(name)),
        (1, entries(strings)),
        (2, entries(ints)),
        (3, Node::Optional(None)),
    ]);
    (STAT_EVENT, body)
}

fn born(unit: AnyUnit, kind: &str, owner: Owner) -> (i64, Node) {
    let mut fields = unit.fields();
    fields.extend([
        (2, text(kind)),
        (3, owner.node()),
        (4, owner.node()),
        (5, Node::Vint(40)),
        (6, Node::Vint(60)),
    ]);
    (UNIT_BORN, Node::Struct(fields))
}

fn upgrade(player: AnyPlayer, name: &str, count: u8) -> (i64, Node) {
    let fields = vec![
        (0, id(player)),
        (1, text(name)),
        (2, Node::Vint(i64::from(count))),
    ];
    (UPGRADE, Node::Struct(fields))
}

impl StreamEvent {
    fn frame(&self) -> (i64, Node) {
        match self {
            Self::PlayerInit { player, team, toon } => {
                let handle = toon.map(ToonParts::text).unwrap_or_default();
                stat(
                    "PlayerInit",
                    vec![("Controller", text("User")), ("ToonHandle", text(&handle))],
                    vec![("PlayerID", id(*player)), ("Team", Node::Vint(*team))],
                )
            }
            Self::PlayerSpawned { player, hero } => stat(
                "PlayerSpawned",
                vec![("Hero", text(HEROES[*hero]))],
                vec![("PlayerID", id(*player))],
            ),
            Self::TalentChosen { player, talent } => stat(
                "TalentChosen",
                vec![("PurchaseName", text(TALENTS[*talent]))],
                vec![("PlayerID", id(*player))],
            ),
            Self::LevelUp { player, level } => stat(
                "LevelUp",
                vec![],
                vec![
                    ("PlayerID", id(*player)),
                    ("Level", Node::Vint(i64::from(*level))),
                ],
            ),
            Self::PlayerDeath { victim, killers } => {
                let mut ints = vec![("PlayerID", id(*victim))];
                ints.extend(killers.iter().map(|killer| ("KillingPlayer", id(*killer))));
                stat("PlayerDeath", vec![], ints)
            }
            Self::HeroBorn { unit, owner, hero } => born(*unit, HEROES[*hero], *owner),
            Self::VehicleBorn {
                unit,
                owner,
                vehicle,
            } => born(*unit, vehicle.unit(), *owner),
            Self::OtherBorn { unit, owner, kind } => born(*unit, OTHER_UNITS[*kind], *owner),
            Self::UnitDied { unit, killer } => {
                let mut fields = unit.fields();
                let killer = killer.map(|killer| Box::new(killer.node()));
                fields.extend([
                    (2, Node::Optional(killer)),
                    (3, Node::Vint(40)),
                    (4, Node::Vint(60)),
                ]);
                (UNIT_DIED, Node::Struct(fields))
            }
            Self::OwnerChanged { unit, owner } => {
                let mut fields = unit.fields();
                fields.extend([(2, owner.node()), (3, owner.node())]);
                (UNIT_OWNER_CHANGE, Node::Struct(fields))
            }
            Self::VehicleUpgraded {
                player,
                vehicle,
                count,
            } => upgrade(*player, &format!("{}Upgrade", vehicle.unit()), *count),
            Self::OtherUpgrade { player, name } => upgrade(*player, OTHER_UPGRADES[*name], 1),
            Self::ScoreResult { when, levels } => (SCORE_RESULT, scoreboard(*when, levels)),
            Self::OtherStat { name, player } => {
                stat(OTHER_STATS[*name], vec![], vec![("PlayerID", id(*player))])
            }
            Self::Other { id, payload } => (*id, Node::Struct(vec![(0, Node::Vint(*payload))])),
        }
    }

    /// What a correct decoder takes from this event; `None` for one it does not follow.
    pub(crate) fn expected(&self) -> Option<TrackerEvent> {
        Some(match self {
            Self::PlayerInit { player, team, toon } => TrackerEvent::PlayerInit {
                player: player.0,
                team: Team::try_from(*team).unwrap(),
                toon: toon.map(|t| ToonHandle::new(t.region, t.realm, t.id)),
            },
            Self::PlayerSpawned { player, hero } => TrackerEvent::PlayerSpawned {
                player: player.0,
                hero: HEROES[*hero].trim_start_matches("Hero").into(),
            },
            Self::TalentChosen { player, talent } => TrackerEvent::TalentChosen {
                player: player.0,
                talent: TALENTS[*talent].into(),
            },
            Self::LevelUp { player, level } => TrackerEvent::LevelUp {
                player: player.0,
                level: *level,
            },
            Self::PlayerDeath { victim, killers } => {
                let mut killers: Vec<PlayerId> = killers.iter().map(|k| k.0).collect();
                killers.sort_unstable();
                killers.dedup();
                TrackerEvent::PlayerDeath {
                    victim: victim.0,
                    killers: killers.into(),
                }
            }
            Self::HeroBorn { unit, owner, .. } => TrackerEvent::Unit(UnitEvent::HeroBorn {
                unit: unit.tag(),
                player: owner.player()?,
            }),
            Self::VehicleBorn { unit, vehicle, .. } => TrackerEvent::Unit(UnitEvent::VehicleBorn {
                unit: unit.tag(),
                vehicle: vehicle.vehicle(),
            }),
            Self::UnitDied { unit, killer } => TrackerEvent::Unit(UnitEvent::Died {
                unit: unit.tag(),
                killer: killer.and_then(Owner::player),
            }),
            Self::OwnerChanged { unit, owner } => TrackerEvent::Unit(UnitEvent::OwnerChanged {
                unit: unit.tag(),
                owner: owner.player(),
            }),
            Self::VehicleUpgraded {
                player,
                vehicle,
                count,
            } => TrackerEvent::Unit(UnitEvent::VehicleUpgraded {
                player: player.0,
                vehicle: vehicle.vehicle(),
                count: *count,
            }),
            Self::ScoreResult {
                when: Scoreboard::MatchOver,
                ..
            } => TrackerEvent::MatchEnded,
            Self::ScoreResult {
                when: Scoreboard::MidMatch,
                ..
            }
            | Self::OtherBorn { .. }
            | Self::OtherUpgrade { .. }
            | Self::OtherStat { .. }
            | Self::Other { .. } => return None,
        })
    }
}

impl TrackerScenario {
    /// The stream's bytes: each event framed as delta, event id, event.
    pub(crate) fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for timed in &self.events {
            let (id, body) = timed.event.frame();
            Node::Choice(1, Box::new(Node::Vint(i64::from(timed.delta)))).encode(&mut out);
            Node::Vint(id).encode(&mut out);
            body.encode(&mut out);
        }
        out
    }

    /// Every frame's game loop and event id, in order.
    pub(crate) fn frames(&self) -> Vec<(GameLoop, i64)> {
        let mut game_loop = 0;
        self.events
            .iter()
            .map(|timed| {
                game_loop += timed.delta;
                (GameLoop::new(game_loop), timed.event.frame().0)
            })
            .collect()
    }

    /// The events a correct decoder takes from the stream, with their game loops.
    pub(crate) fn expected(&self) -> Vec<(GameLoop, TrackerEvent)> {
        self.frames()
            .into_iter()
            .zip(&self.events)
            .filter_map(|((game_loop, _), timed)| Some((game_loop, timed.event.expected()?)))
            .collect()
    }
}

/// A stream cut into chunks, as the game writes it to disk a page at a time.
#[derive(Debug, Clone)]
pub(crate) struct Chunked {
    pub(crate) stream: TrackerScenario,
    /// Chunk lengths; whatever is left after them comes as one last chunk.
    pub(crate) chunks: Vec<usize>,
}

impl TypeGenerator for Chunked {
    fn generate<D: Driver>(driver: &mut D) -> Option<Self> {
        Some(Self {
            stream: driver.produce()?,
            chunks: bolero::produce::<Vec<usize>>()
                .with()
                .len(0usize..=8)
                .values(0usize..=64)
                .generate(driver)?,
        })
    }
}

impl Chunked {
    /// The stream's bytes in its chunks.
    pub(crate) fn pieces(&self) -> Vec<Vec<u8>> {
        let bytes = self.stream.encode();
        let mut rest = bytes.as_slice();
        let mut pieces = Vec::new();
        for &len in &self.chunks {
            let (piece, tail) = rest.split_at(len.min(rest.len()));
            pieces.push(piece.to_vec());
            rest = tail;
        }
        pieces.push(rest.to_vec());
        pieces
    }
}
