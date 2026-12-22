//! The counters of quests: a save's, told apart by when they were added, whether the
//! stream or the save is ahead.

use bolero::{TypeGenerator, check};
use hots_live::game::{Game, Input};
use hots_live::player::{PlayerId, Team};
use hots_live::snapshot::{Added, Origin};
use hots_live::tracker::{GameLoop, TrackerEvent};

use crate::counters_support::{AnyCount, CounterScenario, Limit, added, counters};
use crate::save_support::{Seated, Totals, rejoin_save};

const PLAYERS: [u8; 2] = [1, 2];

/// One of the two players.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
enum Who {
    First,
    Second,
}

impl Who {
    fn id(self) -> PlayerId {
        PlayerId::new(match self {
            Self::First => 1,
            Self::Second => 2,
        })
        .unwrap()
    }
}

/// A counter of the save, by what it came with.
#[derive(Debug, Clone, Copy, TypeGenerator)]
struct Counted {
    who: Who,
    with: With,
    #[generator(1u16..=5)]
    kind: u16,
    count: AnyCount,
}

#[derive(Debug, Clone, Copy, TypeGenerator)]
enum With {
    Hero,
    /// One of the picks, either player's.
    Pick(usize),
    /// Neither: an ability added it.
    Neither,
}

/// A pick, some game loops after the one before.
#[derive(Debug, Clone, Copy, TypeGenerator)]
struct Pick {
    who: Who,
    #[generator(2u32..=2000)]
    after: u32,
}

/// A match with one save on the way.
#[derive(Debug, TypeGenerator)]
struct Match {
    #[generator(bolero::produce::<Vec<Pick>>().with().len(0usize..=7))]
    picks: Vec<Pick>,
    #[generator(bolero::produce::<Vec<Counted>>().with().len(0usize..=10))]
    counted: Vec<Counted>,
    totals: Totals,
    /// How many of the picks the stream has told of when the save is read.
    streamed: usize,
}

const SPAWN: u32 = 10;

impl Match {
    /// Who picks when, in order.
    fn picks(&self) -> Vec<(PlayerId, u32)> {
        let mut at = SPAWN;
        self.picks
            .iter()
            .map(|pick| {
                at += pick.after;
                (pick.who.id(), at)
            })
            .collect()
    }

    /// The save's counters: the game adds them in the loop after what they come with.
    fn counters(&self) -> Vec<CounterScenario> {
        let picks = self.picks();
        self.counted
            .iter()
            .map(|counted| CounterScenario {
                owner: counted.who.id().get(),
                added: match counted.with {
                    With::Pick(n) if !picks.is_empty() => picks[n % picks.len()].1 + 1,
                    With::Hero => SPAWN + 1,
                    With::Pick(_) | With::Neither => SPAWN,
                },
                kind: counted.kind,
                count: counted.count,
                limit: Limit::Between,
            })
            .collect()
    }

    fn save(&self) -> Input {
        let seated = PLAYERS.map(|id| Seated {
            player: PlayerId::new(id).unwrap(),
            toon: None,
            totals: self.totals,
        });
        Input::Save(rejoin_save(&seated).with_counters(counters(&self.counters())))
    }
}

fn tell(game: &mut Game, at: u32, event: TrackerEvent) {
    let at = GameLoop::new(at);
    game.on(Input::Tracker { at, event }).unwrap();
}

/// Two players with their heroes on the map.
fn started() -> Game {
    let mut game = Game::default();
    game.on(Input::NewMatch(None)).unwrap();
    for player in PLAYERS.map(|id| PlayerId::new(id).unwrap()) {
        let seat = TrackerEvent::PlayerInit {
            player,
            team: Team::Order,
            toon: None,
        };
        tell(&mut game, 0, seat);
    }
    for player in PLAYERS.map(|id| PlayerId::new(id).unwrap()) {
        let hero = "Muradin".into();
        tell(
            &mut game,
            SPAWN,
            TrackerEvent::PlayerSpawned { player, hero },
        );
    }
    game
}

#[test]
fn counters_go_to_the_hero_or_the_talent_they_came_with() {
    check!().with_type::<Match>().for_each(|played| {
        let picks = played.picks();
        let streamed = played.streamed % (picks.len() + 1);
        let mut game = started();
        for (n, &(player, at)) in picks.iter().enumerate() {
            if n == streamed {
                game.on(played.save()).unwrap();
            }
            let talent = format!("Talent{n}").into();
            tell(&mut game, at, TrackerEvent::TalentChosen { player, talent });
        }
        if streamed == picks.len() {
            game.on(played.save()).unwrap();
        }

        let all = played.counters();
        for (id, view) in PLAYERS.iter().zip(game.snapshot().players) {
            let player = PlayerId::new(*id).unwrap();
            let theirs = picks.iter().filter(|(who, _)| *who == player);
            let talents = (0..).map(Origin::Talent).zip(theirs.map(|(_, at)| *at));
            let expected: Vec<Added> = std::iter::once((Origin::Hero, SPAWN))
                .chain(talents)
                .map(|(origin, at)| Added {
                    origin,
                    counts: added(&all, player, GameLoop::new(at + 1)).into(),
                })
                .filter(|added| !added.counts.is_empty())
                .collect();
            assert_eq!(view.counters, expected, "player {id}");
        }
    });
}
