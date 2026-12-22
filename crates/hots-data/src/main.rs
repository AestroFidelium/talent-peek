//! hero-texts: writes the texts of the given heroes' talents, or abilities and quests, or
//! of the maps' vehicles, as the JavaScript module the extension imports
//! (`extension/talents.js`, `extension/abilities.js`, `extension/vehicles.js`), to stdout. A number that cannot be computed shows as `?`, a
//! text that cannot be read is left out, and both are logged to stderr.
//!
//!     hero-texts talents|abilities [--extracted DIR] HERO...
//!     hero-texts vehicles [--extracted DIR]
//!
//! HERO is a hero's `CHero` id, as the snapshot's `h` carries it (Muradin, Crusader).

use std::collections::BTreeMap;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, bail};
use hots_data::ability::Ability;
use hots_data::export::{abilities_module, talents_module, vehicles_module};
use hots_data::game::{AbilityText, Game};
use hots_data::hero::Tier;
use hots_data::quest::Quest;
use hots_data::talent::TalentText;
use hots_data::tooltip::Rendered;
use hots_data::vehicle::MAPS;

const USAGE: &str = "usage: hero-texts talents|abilities [--extracted DIR] HERO...
       hero-texts vehicles [--extracted DIR]";

/// Where the game is extracted to unless `--extracted` says otherwise.
const EXTRACTED: &str = "/mnt/Projects/HotsExtracted";

/// Which texts to write.
enum Kind {
    Talents,
    Abilities,
    Vehicles,
}

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_writer(io::stderr)
        .with_ansi(io::stderr().is_terminal())
        .init();
    let mut args = std::env::args().skip(1);
    let kind = match args.next().as_deref() {
        Some("talents") => Kind::Talents,
        Some("abilities") => Kind::Abilities,
        Some("vehicles") => Kind::Vehicles,
        _ => bail!(USAGE),
    };
    let mut root = PathBuf::from(EXTRACTED);
    let mut heroes = Vec::new();
    while let Some(arg) = args.next() {
        if arg == "--extracted" {
            root = args.next().context(USAGE)?.into();
        } else {
            heroes.push(arg);
        }
    }
    // The vehicles are the maps', not a hero's.
    if heroes.is_empty() != matches!(kind, Kind::Vehicles) {
        bail!(USAGE);
    }

    let mut game = Game::load(&root)?;
    let module = match kind {
        Kind::Talents => {
            let (texts, trees) = talents(&game, &heroes)?;
            talents_module(&texts, &trees)
        }
        Kind::Abilities => abilities_module(&abilities(&game, &heroes)?, &quests(&game, &heroes)?),
        Kind::Vehicles => vehicles_module(&vehicles(&mut game, &root)?),
    };
    io::stdout().lock().write_all(module.as_bytes())?;
    Ok(())
}

/// The heroes' talent texts, and their trees without the talents whose text was left out.
type Talents = (BTreeMap<String, TalentText>, BTreeMap<String, Vec<Tier>>);

fn talents(game: &Game, heroes: &[String]) -> anyhow::Result<Talents> {
    let (mut texts, mut trees) = (BTreeMap::new(), BTreeMap::new());
    for id in heroes {
        let hero = game.hero(id).with_context(|| format!("hero {id}"))?;
        for talent in game.talents(&hero) {
            match talent.text {
                Ok(text) => {
                    warn_failures(&talent.id, [&text.text]);
                    texts.insert(talent.id, text);
                }
                Err(error) => tracing::warn!(id = talent.id, %error, "no text"),
            }
        }
        let mut tree = hero.tree().to_vec();
        for tier in &mut tree {
            tier.talents = std::mem::take(&mut tier.talents)
                .into_iter()
                .filter(|talent| texts.contains_key(&talent.id))
                .collect();
        }
        trees.insert(id.clone(), tree);
    }
    Ok((texts, trees))
}

fn abilities(game: &Game, heroes: &[String]) -> anyhow::Result<BTreeMap<String, Vec<Ability>>> {
    let mut texts = BTreeMap::new();
    for id in heroes {
        let hero = game.hero(id).with_context(|| format!("hero {id}"))?;
        texts.insert(id.clone(), readable(game.abilities(&hero)));
    }
    Ok(texts)
}

/// The abilities of each vehicle, by its unit. A map's mod is added before its vehicles
/// are read and stays for the next map's, whose own data then comes later.
fn vehicles(game: &mut Game, root: &Path) -> anyhow::Result<BTreeMap<String, Vec<Ability>>> {
    let mut texts = BTreeMap::new();
    for map in &MAPS {
        game.add_map(root, map.folder)?;
        for &unit in map.vehicles {
            let listed = game
                .vehicle(unit)
                .with_context(|| format!("vehicle {unit}"))?;
            texts.insert(unit.to_owned(), readable(listed));
        }
    }
    Ok(texts)
}

/// The abilities that read; the others are logged.
fn readable(listed: Vec<AbilityText>) -> Vec<Ability> {
    let mut read = Vec::new();
    for listed in listed {
        match listed.ability {
            Ok(ability) => {
                let lines = [&ability.cost, &ability.cooldown];
                warn_failures(
                    &listed.id,
                    lines.into_iter().flatten().chain([&ability.text]),
                );
                read.push(ability);
            }
            Err(error) => tracing::warn!(id = listed.id, %error, "no text"),
        }
    }
    read
}

fn quests(game: &Game, heroes: &[String]) -> anyhow::Result<BTreeMap<String, Vec<Quest>>> {
    let mut texts = BTreeMap::new();
    for id in heroes {
        let hero = game.hero(id).with_context(|| format!("hero {id}"))?;
        let mut read = Vec::new();
        for listed in game.quests(&hero)? {
            match listed.quest {
                Ok(quest) => {
                    warn_failures(&listed.id, [&quest.text]);
                    read.push(quest);
                }
                Err(error) => tracing::warn!(id = listed.id, %error, "no text"),
            }
        }
        texts.insert(id.clone(), read);
    }
    Ok(texts)
}

fn warn_failures<'a>(id: &str, texts: impl IntoIterator<Item = &'a Rendered>) {
    for failure in texts.into_iter().flat_map(|text| &text.failures) {
        tracing::warn!(id, %failure, "left out of the text");
    }
}
