//! The vehicles of the maps' objectives, in the extracted game.

use hots_data::game::Game;
use hots_data::layout::Key;
use hots_data::tooltip::Run;
use hots_data::vehicle::MAPS;

use crate::corpus;
use crate::plain_support::plain;

#[test]
#[ignore = "needs ./corpus/game (see CLAUDE.md)"]
fn every_vehicle_reads_whole() {
    let root = corpus::game();
    let mut game = Game::load(&root).unwrap();
    let mut read = Vec::new();
    for map in &MAPS {
        game.add_map(&root, map.folder).unwrap();
        for unit in map.vehicles {
            for listed in game.vehicle(unit).unwrap() {
                let ability = listed.ability.unwrap();
                assert!(ability.text.failures.is_empty(), "{ability:?}");
                assert!(ability.icon.is_some(), "{unit} {}", ability.id);
                read.push((*unit, ability.key.unwrap(), ability));
            }
        }
    }
    let cards: Vec<_> = read
        .iter()
        .map(|(unit, key, ability)| (*unit, key.as_str(), ability.name.as_str()))
        .collect();
    assert_eq!(
        cards,
        [
            ("VehicleDragon", "Q", "Flame Breath"),
            ("VehicleDragon", "W", "Savage Charge"),
            ("VehicleDragon", "R", "Rubble Maker"),
            ("VehicleDragon", "D", "Leave Dragon"),
            ("VolskayaVehicle", "Q", "Charge"),
            ("VolskayaVehicle", "W", "Rocket Fist"),
            ("VolskayaVehicle", "E", "Shield Emitter"),
            ("VolskayaVehicle", "D", "Leave Vehicle"),
            ("VolskayaVehicleGunner", "Q", "Particle Cannon"),
            ("VolskayaVehicleGunner", "W", "Gatling Cannon"),
            ("VolskayaVehicleGunner", "E", "Scorching Laser"),
            ("VolskayaVehicleGunner", "D", "Leave Vehicle"),
        ]
    );
    let (_, _, breath) = &read[0];
    assert_eq!(breath.key, Some(Key::Q));
    let growing = breath.text.runs.iter().filter_map(|run| match run {
        Run::Upgraded { number, .. } => Some(number.per_upgrade),
        _ => None,
    });
    assert_eq!(growing.count(), 2, "{}", plain(&breath.text.runs));
}
