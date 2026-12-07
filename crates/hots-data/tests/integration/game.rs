use std::fs;

use hots_data::formula::DataRef;
use hots_data::game::{Game, LoadError};

use crate::game_support::{extracted, write};

fn number(game: &Game, field: &str) -> f64 {
    game.data
        .number(&field.parse::<DataRef>().unwrap())
        .unwrap()
}

#[test]
fn the_game_loads_its_mods_in_order_and_only_what_they_include() {
    let dir = tempfile::tempdir().unwrap();
    extracted(dir.path());
    let game = Game::load(dir.path()).unwrap();
    assert!(
        (number(&game, "Effect,Bolt,Amount") - 30.0).abs() < 1e-9,
        "a hero's mod comes last"
    );
    assert!((number(&game, "Effect,Bolt,Period") - 1.0).abs() < 1e-9);
    assert!((number(&game, "Effect,SeerDreadDamage,Amount") - 85.0).abs() < 1e-9);
    assert!((number(&game, "Effect,Plain,Amount") - 7.0).abs() < 1e-9);
    assert_eq!(game.strings.get("UI/Core"), Some("core"));
    assert_eq!(
        game.palette.color("#TooltipNumbers"),
        Some("bfd4fd".parse().unwrap())
    );

    let talents = game.talents(&game.hero("Seer").unwrap());
    let names: Vec<_> = talents
        .iter()
        .map(|talent| {
            (
                talent.id.as_str(),
                talent.text.as_ref().map(|text| text.name.as_str()).ok(),
            )
        })
        .collect();
    assert_eq!(
        names,
        [
            ("SeerGrowingDread", Some("Growing Dread")),
            ("SeerQuickWit", Some("Quick Wit"))
        ]
    );
}

#[test]
fn a_game_without_its_mods_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    assert!(Game::load(dir.path()).is_err());
    write(dir.path(), "heromods/.keep", "");
    write(
        dir.path(),
        "core.stormmod/base.stormdata/GameData.xml",
        "<Includes/>",
    );
    assert!(
        Game::load(dir.path()).is_err(),
        "the heroes' shared data is missing"
    );
}

#[test]
fn a_file_that_cannot_be_read_is_an_error_naming_it() {
    let catalog: fn(&LoadError) -> bool = |error| matches!(error, LoadError::Catalog { .. });
    let xml: fn(&LoadError) -> bool = |error| matches!(error, LoadError::Xml { .. });
    let io: fn(&LoadError) -> bool = |error| matches!(error, LoadError::Io { .. });
    for (path, bytes, kind) in [
        (
            "heromods/zeal.stormmod/base.stormdata/GameData/ZealData.xml",
            &b"<Catalog>"[..],
            catalog,
        ),
        (
            "heromods/zeal.stormmod/base.stormdata/GameData.xml",
            b"<Includes>",
            xml,
        ),
        (
            "core.stormmod/base.stormdata/UI/FontStyles.StormStyle",
            b"<StyleFile>",
            xml,
        ),
        // Not UTF-8.
        (
            "heroesdata.stormmod/base.stormdata/GameData/Heroes/SeerData.xml",
            b"\xff\xfe<Catalog/>",
            io,
        ),
    ] {
        let dir = tempfile::tempdir().unwrap();
        extracted(dir.path());
        fs::write(dir.path().join(path), bytes).unwrap();
        let error = Game::load(dir.path()).unwrap_err();
        assert!(kind(&error), "{path}: {error:?}");
        assert!(error.to_string().ends_with(path), "{error}");
    }
}

#[test]
fn a_file_a_mod_may_do_without_is_an_error_when_it_is_there_but_unreadable() {
    let dir = tempfile::tempdir().unwrap();
    extracted(dir.path());
    let list = dir.path().join("core.stormmod/base.stormdata/GameData.xml");
    fs::remove_file(&list).unwrap();
    fs::create_dir(&list).unwrap();
    assert!(matches!(
        Game::load(dir.path()),
        Err(LoadError::Io { path, .. }) if path == list
    ));
}
