use std::process::Command;

use crate::game_support::extracted;

fn hero_texts(kind: &str) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_hero-texts"));
    command.arg(kind);
    command
}

#[test]
fn the_program_writes_the_module_of_the_heroes_it_is_given() {
    let dir = tempfile::tempdir().unwrap();
    extracted(dir.path());
    let output = hero_texts("talents")
        .arg("--extracted")
        .arg(dir.path())
        .arg("Seer")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let module = String::from_utf8(output.stdout).unwrap();
    assert!(module.contains("export const TALENTS = {"), "{module}");
    assert!(module.contains("\"Growing Dread\""), "{module}");
    assert!(module.contains("\"Quick Wit\""), "{module}");
}

#[test]
fn the_program_needs_a_hero_and_a_game() {
    let dir = tempfile::tempdir().unwrap();
    extracted(dir.path());
    let without_heroes = hero_texts("talents")
        .arg("--extracted")
        .arg(dir.path())
        .output()
        .unwrap();
    assert!(!without_heroes.status.success());
    assert!(String::from_utf8_lossy(&without_heroes.stderr).contains("usage: hero-texts"));
    for kind in ["", "skins", "--extracted"] {
        let output = hero_texts(kind).arg("Seer").output().unwrap();
        assert!(!output.status.success(), "{kind}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("usage: hero-texts"),
            "{kind}"
        );
    }
    let no_folder = hero_texts("talents")
        .arg("Seer")
        .arg("--extracted")
        .output()
        .unwrap();
    assert!(!no_folder.status.success());
    assert!(String::from_utf8_lossy(&no_folder.stderr).contains("usage: hero-texts"));

    for kind in ["talents", "abilities"] {
        let unknown_hero = hero_texts(kind)
            .arg("--extracted")
            .arg(dir.path())
            .arg("Nobody")
            .output()
            .unwrap();
        assert!(!unknown_hero.status.success(), "{kind}");
        assert!(
            String::from_utf8_lossy(&unknown_hero.stderr).contains("hero Nobody"),
            "{kind}"
        );
    }

    let empty = tempfile::tempdir().unwrap();
    let no_game = hero_texts("talents")
        .arg("--extracted")
        .arg(empty.path())
        .arg("Seer")
        .output()
        .unwrap();
    assert!(!no_game.status.success());
}

#[test]
fn the_program_leaves_out_what_it_cannot_read_and_says_so() {
    let dir = tempfile::tempdir().unwrap();
    extracted(dir.path());
    let output = hero_texts("talents")
        .arg("--extracted")
        .arg(dir.path())
        .arg("Zeal")
        .output()
        .unwrap();
    assert!(output.status.success());
    let module = String::from_utf8(output.stdout).unwrap();
    assert!(module.contains("Deals ? damage."), "{module}");
    assert!(!module.contains("ZealMute"), "{module}");
    let log = String::from_utf8_lossy(&output.stderr);
    assert!(log.contains("left out of the text"), "{log}");
    assert!(log.contains("no text"), "{log}");
}

#[test]
fn the_program_writes_the_module_of_the_heroes_abilities() {
    let dir = tempfile::tempdir().unwrap();
    extracted(dir.path());
    let output = hero_texts("abilities")
        .arg("--extracted")
        .arg(dir.path())
        .arg("Seer")
        .arg("Zeal")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let module = String::from_utf8(output.stdout).unwrap();
    assert!(module.contains("export const ABILITIES = {"), "{module}");
    assert!(module.contains("\"Dread Bolt\""), "{module}");
    assert!(module.contains("Charge Cooldown: 9 seconds"), "{module}");
    // Zeal's one ability has no strings: left out, and said so.
    assert!(module.contains("\"Zeal\": []"), "{module}");
    let log = String::from_utf8_lossy(&output.stderr);
    assert!(
        log.contains("ZealSilence") && log.contains("no text"),
        "{log}"
    );
}

#[test]
fn the_module_of_the_abilities_holds_the_quests_it_can_read() {
    let dir = tempfile::tempdir().unwrap();
    extracted(dir.path());
    let output = hero_texts("abilities")
        .arg("--extracted")
        .arg(dir.path())
        .arg("Seer")
        .arg("Zeal")
        .output()
        .unwrap();
    assert!(output.status.success());
    let module = String::from_utf8(output.stdout).unwrap();
    let (_, quests) = module.split_once("export const QUESTS = {").unwrap();
    assert!(quests.contains("\"Broken\""), "{quests}");
    assert!(!quests.contains("\"Seer\""), "{quests}");
    // One quest's formula is wrong, the other has no strings: both are said so.
    let log = String::from_utf8_lossy(&output.stderr);
    assert!(
        log.contains("ZealBrokenButton") && log.contains("left out of the text"),
        "{log}"
    );
    assert!(
        log.contains("ZealMuteButton") && log.contains("no text"),
        "{log}"
    );
}
