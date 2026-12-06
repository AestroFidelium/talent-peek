//! Tracker streams (`replay.tracker.events`) built from named events, in the shape the
//! game writes them, and the events a correct decoder takes from them.

use bolero::{Driver, TypeGenerator, ValueGenerator};
use hots_live::player::{PlayerId, Team};
use hots_live::toon::ToonHandle;
use hots_live::tracker::{GameLoop, TrackerEvent};

use crate::ids_support::{AnyPlayer, ToonParts};
use crate::versioned_support::Node;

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
    /// An event of another kind (unit born, upgrade, …).
    Other {
        #[generator(0i64..STAT_EVENT)]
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
            Self::ScoreResult {
                when: Scoreboard::MatchOver,
                ..
            } => TrackerEvent::MatchEnded,
            Self::ScoreResult {
                when: Scoreboard::MidMatch,
                ..
            }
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
