//! What happens to a match, step by step, as the shell reports it to the core.

use bolero::TypeGenerator;
use hots_live::player::{PlayerId, Team};
use hots_live::toon::ToonHandle;
use hots_live::tracker::TrackerEvent;

use crate::ids_support::ToonParts;
use crate::lobby_support::LobbyScenario;
use crate::save_support::Totals;

const HEROES: &[&str] = &["Muradin", "Barbarian", "FaerieDragon"];
const TALENTS: &[&str] = &[
    "MuradinMasteryThunderburn",
    "BarbarianFuriousBlow",
    "GenericTalentFollowThrough",
];

/// One of three players: few enough that events often meet the players they name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
pub(crate) struct Who(#[generator(1u8..=3)] u8);

impl Who {
    pub(crate) fn id(self) -> PlayerId {
        PlayerId::new(self.0).unwrap()
    }
}

/// An account: one of a few, so the accounts on the streamer's machine often seat a
/// player, or any other.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum Account {
    Few(#[generator(1u32..=3)] u32),
    Any(ToonParts),
}

impl Account {
    pub(crate) fn toon(self) -> ToonHandle {
        match self {
            Self::Few(id) => ToonHandle::new(2, 1, id),
            Self::Any(t) => ToonHandle::new(t.region, t.realm, t.id),
        }
    }
}

#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum Side {
    Order,
    Chaos,
}

/// A tracker event about the three players.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) enum Event {
    Init {
        who: Who,
        side: Side,
        /// `None`: a computer player.
        toon: Option<Account>,
    },
    Spawn {
        who: Who,
        #[generator(0usize..HEROES.len())]
        hero: usize,
    },
    Talent {
        who: Who,
        #[generator(0usize..TALENTS.len())]
        talent: usize,
    },
    LevelUp {
        who: Who,
        #[generator(1u8..=30)]
        level: u8,
    },
    Death {
        victim: Who,
        #[generator(bolero::produce::<Vec<Who>>().with().len(0usize..=3))]
        killers: Vec<Who>,
    },
    MatchOver,
}

impl Event {
    /// The event as the decoder hands it out: killers in id order, each once.
    pub(crate) fn decoded(&self) -> TrackerEvent {
        match self {
            Self::Init { who, side, toon } => TrackerEvent::PlayerInit {
                player: who.id(),
                team: match side {
                    Side::Order => Team::Order,
                    Side::Chaos => Team::Chaos,
                },
                toon: toon.map(Account::toon),
            },
            Self::Spawn { who, hero } => TrackerEvent::PlayerSpawned {
                player: who.id(),
                hero: HEROES[*hero].into(),
            },
            Self::Talent { who, talent } => TrackerEvent::TalentChosen {
                player: who.id(),
                talent: TALENTS[*talent].into(),
            },
            Self::LevelUp { who, level } => TrackerEvent::LevelUp {
                player: who.id(),
                level: *level,
            },
            Self::Death { victim, killers } => {
                let mut killers: Vec<PlayerId> = killers.iter().map(|k| k.id()).collect();
                killers.sort_unstable();
                killers.dedup();
                TrackerEvent::PlayerDeath {
                    victim: victim.id(),
                    killers: killers.into(),
                }
            }
            Self::MatchOver => TrackerEvent::MatchEnded,
        }
    }
}

/// Whose players a rejoin save seats.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum Whose {
    /// The players the match seated so far.
    ThisMatch,
    /// Someone the match never seated, as an old save of another match would.
    Stranger,
}

/// One thing the shell reports.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) enum Step {
    /// A new match is loading; `None` when its lobby could not be read.
    NewMatch {
        lobby: Option<LobbyScenario>,
    },
    /// The accounts with a folder on the streamer's machine.
    Accounts {
        #[generator(bolero::produce::<Vec<Account>>().with().len(0usize..=3))]
        accounts: Vec<Account>,
    },
    Event(Event),
    /// A rejoin save, with these totals for the players in id order.
    Save {
        whose: Whose,
        totals: [Totals; 4],
    },
}

/// What the shell reports over a session.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct Session {
    #[generator(bolero::produce::<Vec<Step>>().with().len(0usize..=40))]
    pub(crate) steps: Vec<Step>,
}
