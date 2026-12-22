//! Solo kills: counted from the blows the stream shows, set right by each save.

use bolero::{TypeGenerator, check};
use hots_live::game::{Game, Input};
use hots_live::player::{PlayerId, Team};
use hots_live::tracker::{GameLoop, TrackerEvent, UnitEvent, UnitTag};

use crate::save_support::{Seated, Tally, Totals, rejoin_save};

const PLAYERS: u8 = 4;

/// One of two players of a team.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
enum Seat {
    First,
    Second,
}

impl Seat {
    fn other(self) -> Self {
        match self {
            Self::First => Self::Second,
            Self::Second => Self::First,
        }
    }
}

/// The team that loses a hero.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Losing {
    Order,
    Chaos,
}

impl Losing {
    fn id(self, seat: Seat) -> PlayerId {
        let first = match self {
            Self::Order => 1,
            Self::Chaos => 3,
        };
        PlayerId::new(first + u8::from(seat == Seat::Second)).unwrap()
    }

    fn enemies(self) -> Self {
        match self {
            Self::Order => Self::Chaos,
            Self::Chaos => Self::Order,
        }
    }
}

/// What the stream shows of a killing blow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
enum Shown {
    /// The unit dies in the same game loop as the player.
    Together,
    /// The unit dies a loop earlier, as it mostly does.
    LoopEarlier,
    /// The unit dies long after the player does (Tyrael), or never (Leoric).
    Not,
}

/// A hero's death.
#[derive(Debug, Clone, Copy, TypeGenerator)]
struct Death {
    losing: Losing,
    victim: Seat,
    killer: Seat,
    assisted: bool,
    shown: Shown,
}

/// A match with one save on the way.
#[derive(Debug, TypeGenerator)]
struct Match {
    #[generator(bolero::produce::<Vec<Death>>().with().len(0usize..=12))]
    deaths: Vec<Death>,
    totals: Totals,
    /// How many of the deaths the save counts, …
    saved: usize,
    /// … and how many the stream has told of when the save is read.
    streamed: usize,
}

impl Match {
    /// What the game counts for each player over its first `deaths` deaths.
    fn tally(&self, deaths: usize, player: PlayerId) -> Tally {
        let mut tally = Tally {
            solo_kills: 0,
            assists: 0,
            deaths: 0,
        };
        for death in &self.deaths[..deaths] {
            let enemies = death.losing.enemies();
            tally.deaths += u16::from(death.losing.id(death.victim) == player);
            tally.solo_kills += u16::from(enemies.id(death.killer) == player);
            tally.assists +=
                u16::from(death.assisted && enemies.id(death.killer.other()) == player);
        }
        tally
    }

    fn save(&self, deaths: usize) -> Input {
        let seated: Vec<Seated> = players()
            .map(|player| Seated {
                player,
                toon: None,
                totals: Totals {
                    score: self.tally(deaths, player),
                    ..self.totals
                },
            })
            .collect();
        Input::Save(rejoin_save(&seated))
    }
}

fn players() -> impl Iterator<Item = PlayerId> {
    (1..=PLAYERS).filter_map(PlayerId::new)
}

fn unit(player: PlayerId) -> UnitTag {
    UnitTag::new(u32::from(player.get()), 1)
}

fn tell(game: &mut Game, at: u32, event: TrackerEvent) {
    let at = GameLoop::new(at);
    game.on(Input::Tracker { at, event }).unwrap();
}

fn started() -> Game {
    let mut game = Game::default();
    game.on(Input::NewMatch(None)).unwrap();
    for player in players() {
        let team = if player.get() <= 2 {
            Team::Order
        } else {
            Team::Chaos
        };
        let seat = TrackerEvent::PlayerInit {
            player,
            team,
            toon: None,
        };
        tell(&mut game, 0, seat);
        let born = UnitEvent::HeroBorn {
            unit: unit(player),
            player,
        };
        tell(&mut game, 0, TrackerEvent::Unit(born));
    }
    game
}

#[test]
fn solo_kills_are_the_blows_shown_and_those_the_save_counts() {
    check!().with_type::<Match>().for_each(|played| {
        let saved = played.saved % (played.deaths.len() + 1);
        let streamed = played.streamed % (played.deaths.len() + 1);
        let mut game = started();
        for (n, death) in (0u32..).zip(&played.deaths) {
            if usize::try_from(n).unwrap() == streamed {
                game.on(played.save(saved)).unwrap();
            }
            let at = 100 * (n + 1);
            let victim = death.losing.id(death.victim);
            let killer = death.losing.enemies().id(death.killer);
            let dies = |killer| {
                TrackerEvent::Unit(UnitEvent::Died {
                    unit: unit(victim),
                    killer: Some(killer),
                })
            };
            match death.shown {
                Shown::Together => tell(&mut game, at, dies(killer)),
                Shown::LoopEarlier => tell(&mut game, at - 1, dies(killer)),
                Shown::Not => {}
            }
            let mut killers = vec![killer];
            if death.assisted {
                killers.push(death.losing.enemies().id(death.killer.other()));
                killers.sort_unstable();
            }
            let killers = killers.into();
            tell(&mut game, at, TrackerEvent::PlayerDeath { victim, killers });
            if death.shown == Shown::Not {
                tell(&mut game, at + 63, dies(killer));
            }
            for view in game.snapshot().players {
                assert!(view.solo_kills <= view.takedowns, "{view:?}");
            }
        }
        if streamed == played.deaths.len() {
            game.on(played.save(saved)).unwrap();
        }

        let all = played.deaths.len();
        for (player, view) in players().zip(game.snapshot().players) {
            let missed = played.deaths[saved..].iter().filter(|death| {
                death.shown == Shown::Not && death.losing.enemies().id(death.killer) == player
            });
            let truth = played.tally(all, player);
            assert_eq!(
                usize::from(view.solo_kills) + missed.count(),
                usize::from(truth.solo_kills)
            );
            assert_eq!(view.takedowns, truth.expected().takedowns);
            assert_eq!(view.deaths, truth.deaths);
        }
    });
}

/// Whoever strikes the blow, only a player the game credits with the takedown gets it:
/// a minion, or the hero themselves (Tyrael's unit), does not.
#[test]
fn a_blow_by_no_credited_player_is_no_solo_kill() {
    let [first, _, third, fourth] = [1, 2, 3, 4].map(|id| PlayerId::new(id).unwrap());
    let minions = PlayerId::new(12).unwrap();
    for killer in [None, Some(minions), Some(first), Some(fourth)] {
        let mut game = started();
        let died = UnitEvent::Died {
            unit: unit(first),
            killer,
        };
        tell(&mut game, 10, TrackerEvent::Unit(died));
        let death = TrackerEvent::PlayerDeath {
            victim: first,
            killers: [third].into(),
        };
        tell(&mut game, 11, death);
        let views = game.snapshot().players;
        assert!(views.iter().all(|view| view.solo_kills == 0), "{killer:?}");
        assert_eq!(views[2].takedowns, 1);
    }
}
