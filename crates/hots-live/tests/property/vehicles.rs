//! The objective vehicles: who sits in one, and how far the map upgraded it.

use bolero::{TypeGenerator, check};
use hots_live::game::{Game, Input};
use hots_live::player::{PlayerId, Team};
use hots_live::snapshot::Ride;
use hots_live::tracker::{GameLoop, TrackerEvent, UnitEvent, UnitTag, Vehicle};

use crate::game_support::{Event, Side, Step, UnitStep, Who};
use crate::model_support::Model;
use crate::tracker_support::AnyVehicle;

/// One go of a player in a vehicle.
#[derive(Debug, Clone, Copy, TypeGenerator)]
struct Drive {
    vehicle: AnyVehicle,
    /// Upgrades the map gives the driver's vehicles as they get in.
    #[generator(0u8..=12)]
    upgrades: u8,
    left: Left,
}

/// How a drive ends.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Left {
    /// The driver leaves and the vehicle goes back to the map.
    Out,
    /// It goes to the team's minion player.
    ToMinions,
    /// It is destroyed.
    Destroyed,
}

fn player(id: u8) -> PlayerId {
    PlayerId::new(id).unwrap()
}

fn tell(game: &mut Game, event: UnitEvent) {
    let event = TrackerEvent::Unit(event);
    let at = GameLoop::default();
    game.on(Input::Tracker { at, event }).unwrap();
}

fn ride(game: &Game) -> Option<Ride> {
    game.snapshot().players[0].vehicle
}

#[test]
fn a_player_rides_a_vehicle_from_getting_in_to_leaving_it() {
    check!().with_type::<Vec<Drive>>().for_each(|drives| {
        let mut game = Game::default();
        game.on(Input::NewMatch(None)).unwrap();
        // The map's first vehicle stands there before any player is seated.
        let standing = UnitTag::new(0, 1);
        let vehicle = Vehicle::DragonKnight;
        tell(
            &mut game,
            UnitEvent::VehicleBorn {
                unit: standing,
                vehicle,
            },
        );
        for id in [1, 2] {
            let event = TrackerEvent::PlayerInit {
                player: player(id),
                team: Team::Order,
                toon: None,
            };
            let at = GameLoop::default();
            game.on(Input::Tracker { at, event }).unwrap();
        }
        let enter = |unit| UnitEvent::OwnerChanged {
            unit,
            owner: Some(player(1)),
        };
        tell(&mut game, enter(standing));
        assert_eq!(ride(&game), Some(Ride { vehicle, level: 0 }));
        tell(
            &mut game,
            UnitEvent::OwnerChanged {
                unit: standing,
                owner: None,
            },
        );

        let mut levels = Vec::new();
        for (index, drive) in (1..).zip(drives) {
            assert_eq!(ride(&game), None);
            let unit = UnitTag::new(index, 1);
            let vehicle = drive.vehicle.vehicle();
            tell(&mut game, UnitEvent::VehicleBorn { unit, vehicle });
            tell(&mut game, enter(unit));
            // The map upgrades the team's minion player too.
            for id in [1, 11] {
                let upgraded = UnitEvent::VehicleUpgraded {
                    player: player(id),
                    vehicle,
                    count: drive.upgrades,
                };
                tell(&mut game, upgraded);
            }
            levels.push((drive.vehicle, u16::from(drive.upgrades)));
            let level = levels
                .iter()
                .filter(|(of, _)| *of == drive.vehicle)
                .map(|(_, count)| count)
                .sum();
            assert_eq!(ride(&game), Some(Ride { vehicle, level }));
            assert_eq!(game.snapshot().players[1].vehicle, None);
            let leave = |owner| UnitEvent::OwnerChanged { unit, owner };
            tell(
                &mut game,
                match drive.left {
                    Left::Out => leave(None),
                    Left::ToMinions => leave(Some(player(11))),
                    Left::Destroyed => UnitEvent::Died { unit, killer: None },
                },
            );
        }
        assert_eq!(ride(&game), None);
    });
}

/// A match where only units keep changing, for the three players to meet them often.
#[derive(Debug, TypeGenerator)]
struct Busy {
    seats: [Who; 3],
    #[generator(bolero::produce::<Vec<UnitStep>>().with().len(0usize..=40))]
    steps: Vec<UnitStep>,
}

#[test]
fn units_changing_hands_follow_the_model() {
    check!().with_type::<Busy>().for_each(|busy| {
        let mut game = Game::default();
        let mut model = Model::default();
        let seats = busy.seats.map(|who| Event::Init {
            who,
            side: Side::Order,
            toon: None,
        });
        let units = busy.steps.iter().copied().map(Event::Unit);
        let events = seats
            .into_iter()
            .chain(units)
            .map(|event| Step::Event { after: 0, event });
        for step in std::iter::once(Step::NewMatch { lobby: None }).chain(events) {
            let (input, expected) = model.step(&step);
            assert_eq!(game.on(input), expected, "{step:?}");
            assert_eq!(game.snapshot(), model.snapshot(), "{step:?}");
        }
    });
}
