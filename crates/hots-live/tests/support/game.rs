//! What happens to a match, step by step, as the shell reports it to the core.

use bolero::TypeGenerator;
use hots_live::player::{PlayerId, Team};
use hots_live::toon::ToonHandle;
use hots_live::tracker::{TrackerEvent, UnitEvent};

use crate::counters_support::{AnyCount, CounterScenario, Limit};
use crate::ids_support::ToonParts;
use crate::lobby_support::LobbyScenario;
use crate::save_support::Totals;
use crate::tracker_support::{AnyUnit, AnyVehicle};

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

/// Whose a unit is.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum Holder {
    Seat(Who),
    /// The computer player that owns a team's minions, never seated.
    Minions,
    /// The map.
    Nobody,
}

impl Holder {
    fn player(self) -> Option<PlayerId> {
        match self {
            Self::Seat(who) => Some(who.id()),
            Self::Minions => PlayerId::new(11),
            Self::Nobody => None,
        }
    }
}

/// What happens to a unit.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum UnitStep {
    HeroBorn {
        unit: AnyUnit,
        who: Who,
    },
    VehicleBorn {
        unit: AnyUnit,
        vehicle: AnyVehicle,
    },
    OwnerChanged {
        unit: AnyUnit,
        owner: Holder,
    },
    Died {
        unit: AnyUnit,
        killer: Holder,
    },
    VehicleUpgraded {
        who: Who,
        vehicle: AnyVehicle,
        #[generator(0u8..=9)]
        count: u8,
    },
}

impl UnitStep {
    fn decoded(self) -> UnitEvent {
        match self {
            Self::HeroBorn { unit, who } => UnitEvent::HeroBorn {
                unit: unit.tag(),
                player: who.id(),
            },
            Self::VehicleBorn { unit, vehicle } => UnitEvent::VehicleBorn {
                unit: unit.tag(),
                vehicle: vehicle.vehicle(),
            },
            Self::OwnerChanged { unit, owner } => UnitEvent::OwnerChanged {
                unit: unit.tag(),
                owner: owner.player(),
            },
            Self::Died { unit, killer } => UnitEvent::Died {
                unit: unit.tag(),
                killer: killer.player(),
            },
            Self::VehicleUpgraded {
                who,
                vehicle,
                count,
            } => UnitEvent::VehicleUpgraded {
                player: who.id(),
                vehicle: vehicle.vehicle(),
                count,
            },
        }
    }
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
    Unit(UnitStep),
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
            Self::Unit(step) => TrackerEvent::Unit(step.decoded()),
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

/// When a counter was added.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum Moment {
    /// With the hero.
    Spawn,
    /// With the player's nth talent.
    Pick(#[generator(0usize..=2)] usize),
    /// Some time else: by an ability, say.
    Loop(#[generator(0u32..=9)] u32),
}

/// A token counter in a rejoin save.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) struct CounterStep {
    pub(crate) who: Who,
    pub(crate) moment: Moment,
    #[generator(1u16..=5)]
    kind: u16,
    count: AnyCount,
}

impl CounterStep {
    /// The counter, added at game loop `added`.
    pub(crate) fn at(self, added: u32) -> CounterScenario {
        CounterScenario {
            owner: self.who.id().get(),
            added,
            kind: self.kind,
            count: self.count,
            limit: Limit::Between,
        }
    }
}

/// What was read of a rejoin save's counters.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) enum SavedCounters {
    /// They could not be.
    Unread,
    Read(
        #[generator(bolero::produce::<Vec<CounterStep>>().with().len(0usize..=8))] Vec<CounterStep>,
    ),
}

/// One thing the shell reports.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) enum Step {
    /// A new match is loading; `None` when its lobby could not be read.
    NewMatch { lobby: Option<LobbyScenario> },
    /// The accounts with a folder on the streamer's machine.
    Accounts {
        #[generator(bolero::produce::<Vec<Account>>().with().len(0usize..=3))]
        accounts: Vec<Account>,
    },
    /// An event of the tracker stream, some game loops after the last one.
    Event {
        #[generator(0u32..=2)]
        after: u32,
        event: Event,
    },
    /// A rejoin save, with these totals for the players in id order.
    Save {
        whose: Whose,
        totals: [Totals; 4],
        counters: SavedCounters,
    },
}

/// What the shell reports over a session.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct Session {
    #[generator(bolero::produce::<Vec<Step>>().with().len(0usize..=40))]
    pub(crate) steps: Vec<Step>,
}
