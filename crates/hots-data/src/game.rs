//! The extracted game on disk: which of its files the game loads, and in which order.
//! The only module that reads files.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::ability::Ability;
use crate::button::TextError;
use crate::data::{CatalogFileError, GameData, LookupError};
use crate::hero::Hero;
use crate::palette::Palette;
use crate::quest::Quest;
use crate::strings::GameStrings;
use crate::talent::TalentText;
use crate::vehicle::Vehicle;

/// Where the maps' mods are.
const MAPS: &str = "heroesmapmods/battlegroundmapmods";

/// The game's data, strings and colours, as the client loads them: the core mod, the
/// heroes' shared data, then each hero's mod.
#[derive(Debug, Default)]
pub struct Game {
    /// The catalogs.
    pub data: GameData,
    /// The English strings.
    pub strings: GameStrings,
    /// The colour constants and font styles.
    pub palette: Palette,
}

/// A talent of a hero's tree, or why its text cannot be read.
#[derive(Debug, Clone)]
pub struct HeroTalent {
    /// The `CTalent` id.
    pub id: String,
    /// Its text.
    pub text: Result<TalentText, TextError>,
}

/// An ability a hero's hero-select screen or a vehicle's command card lists, or why its
/// tooltip cannot be read.
#[derive(Debug, Clone)]
pub struct AbilityText {
    /// Its button's id.
    pub id: String,
    /// Its tooltip.
    pub ability: Result<Ability, TextError>,
}

/// A quest a hero has from the start, or why its text cannot be read.
#[derive(Debug, Clone)]
pub struct HeroQuest {
    /// Its button's id.
    pub id: String,
    /// Its text.
    pub quest: Result<Quest, TextError>,
}

/// Why the extracted game cannot be loaded.
#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    /// A file or folder the game needs cannot be read.
    #[error("cannot read {}", path.display())]
    Io {
        /// The file or folder.
        path: PathBuf,
        /// What went wrong.
        source: io::Error,
    },
    /// A catalog file is malformed.
    #[error("cannot read the catalog {}", path.display())]
    Catalog {
        /// The file.
        path: PathBuf,
        /// What is wrong with it.
        source: CatalogFileError,
    },
    /// A mod's list of catalogs or a style file is malformed.
    #[error("cannot read {}", path.display())]
    Xml {
        /// The file.
        path: PathBuf,
        /// What is wrong with it.
        source: roxmltree::Error,
    },
}

impl Game {
    /// Loads the game extracted from CASC into `root` (the folder holding
    /// `core.stormmod`, `heroesdata.stormmod` and `heromods`).
    ///
    /// # Errors
    ///
    /// When a mod's folder or a file it loads cannot be read, or a file is malformed.
    pub fn load(root: &Path) -> Result<Self, LoadError> {
        let heromods = root.join("heromods");
        let mut mods = vec![root.join("core.stormmod"), root.join("heroesdata.stormmod")];
        mods.extend(sorted(&heromods, Path::is_dir)?);
        let mut game = Self::default();
        for folder in mods {
            game.add_mod(&folder)?;
        }
        Ok(game)
    }

    /// Adds the mod of the map `name` to the game loaded from the same `root`: what a
    /// match on that map changes, its vehicles' data and strings among it.
    ///
    /// # Errors
    ///
    /// When there is no such mod, a file of it cannot be read, or one is malformed.
    pub fn add_map(&mut self, root: &Path, name: &str) -> Result<(), LoadError> {
        self.add_mod(&root.join(MAPS).join(format!("{name}.stormmod")))
    }

    /// The hero with this `CHero` id.
    ///
    /// # Errors
    ///
    /// When there is no such hero, or its data is malformed.
    pub fn hero(&self, id: &str) -> Result<Hero, LookupError> {
        Hero::read(&self.data, id)
    }

    /// The hero's talents, in the order of its tree.
    #[must_use]
    pub fn talents(&self, hero: &Hero) -> Vec<HeroTalent> {
        hero.talents()
            .map(|id| HeroTalent {
                id: id.to_owned(),
                text: TalentText::read(&self.data, &self.strings, &self.palette, hero, id),
            })
            .collect()
    }

    /// The abilities the hero's hero-select screen lists, in its order.
    #[must_use]
    pub fn abilities(&self, hero: &Hero) -> Vec<AbilityText> {
        hero.abilities()
            .iter()
            .map(|listed| AbilityText {
                id: listed.button.clone(),
                ability: Ability::read(&self.data, &self.strings, &self.palette, hero, listed),
            })
            .collect()
    }

    /// The abilities on the command card of the vehicle with this `CUnit` id, by their
    /// keys.
    ///
    /// # Errors
    ///
    /// When there is no such unit.
    pub fn vehicle(&self, unit: &str) -> Result<Vec<AbilityText>, LookupError> {
        let vehicle = Vehicle::read(&self.data, unit)?;
        let (data, strings, palette) = (&self.data, &self.strings, &self.palette);
        Ok(vehicle
            .abilities()
            .iter()
            .map(|listed| AbilityText {
                id: listed.button.clone(),
                ability: Ability::of_vehicle(data, strings, palette, &vehicle, listed),
            })
            .collect())
    }

    /// The quests the hero has from the start.
    ///
    /// # Errors
    ///
    /// When the parents of a behavior of the hero are missing or go round in a circle.
    pub fn quests(&self, hero: &Hero) -> Result<Vec<HeroQuest>, LookupError> {
        Ok(hero
            .quests(&self.data)?
            .into_iter()
            .map(|base| HeroQuest {
                quest: Quest::read(&self.data, &self.strings, &self.palette, hero, &base),
                id: base.button,
            })
            .collect())
    }

    fn add_mod(&mut self, folder: &Path) -> Result<(), LoadError> {
        if !folder.is_dir() {
            return Err(LoadError::Io {
                path: folder.to_owned(),
                source: io::ErrorKind::NotFound.into(),
            });
        }
        let base = folder.join("base.stormdata");
        for path in catalog_files(&base)? {
            let xml = read(&path)?;
            self.data
                .add_catalog(&xml)
                .map_err(|source| LoadError::Catalog { path, source })?;
        }
        let styles = base.join("UI/FontStyles.StormStyle");
        if let Some(xml) = read_if_there(&styles)? {
            self.palette
                .add_styles(&xml)
                .map_err(|source| LoadError::Xml {
                    path: styles,
                    source,
                })?;
        }
        if let Some(text) =
            read_if_there(&folder.join("enus.stormdata/LocalizedData/GameStrings.txt"))?
        {
            let Ok(strings) = text.parse();
            self.strings.extend(strings);
        }
        Ok(())
    }
}

/// The catalog files a mod loads: each catalog's own file at the top of `GameData`
/// (loaded without being listed), then those its `GameData.xml` lists, in that order. The
/// game's storage ignores case and the lists do not keep to the extracted files' (239
/// listed paths differ only in case), so neither does this; a listed file that is not
/// there at all (two announcers' sound data) is skipped.
fn catalog_files(base: &Path) -> Result<Vec<PathBuf>, LoadError> {
    let folder = base.join("GameData");
    let mut files = if folder.is_dir() {
        sorted(&folder, |path| path.extension().is_some_and(|e| e == "xml"))?
    } else {
        Vec::new()
    };
    let list_path = base.join("GameData.xml");
    let Some(list) = read_if_there(&list_path)? else {
        return Ok(files);
    };
    let document = roxmltree::Document::parse(&list).map_err(|source| LoadError::Xml {
        path: list_path,
        source,
    })?;
    for listed in document
        .descendants()
        .filter(|node| node.has_tag_name("Catalog"))
    {
        let Some(relative) = listed.attribute("path") else {
            continue;
        };
        match resolve(base, relative) {
            Some(path) if !files.contains(&path) => files.push(path),
            Some(_) => {}
            None => {
                tracing::warn!(base = %base.display(), relative, "a listed catalog file is not there");
            }
        }
    }
    Ok(files)
}

/// `relative` under `base`, each part matched whatever its case.
fn resolve(base: &Path, relative: &str) -> Option<PathBuf> {
    relative
        .split(['/', '\\'])
        .filter(|part| !part.is_empty())
        .try_fold(base.to_owned(), |folder, part| {
            let exact = folder.join(part);
            if exact.exists() {
                return Some(exact);
            }
            fs::read_dir(&folder)
                .ok()?
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .find(|path| {
                    path.file_name()
                        .and_then(|name| name.to_str())
                        .is_some_and(|name| name.eq_ignore_ascii_case(part))
                })
        })
}

/// The entries of `folder` that `keep` accepts, sorted by path.
fn sorted(folder: &Path, keep: impl Fn(&Path) -> bool) -> Result<Vec<PathBuf>, LoadError> {
    let io_error = |source| LoadError::Io {
        path: folder.to_owned(),
        source,
    };
    let mut paths = fs::read_dir(folder)
        .map_err(io_error)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(io_error)?;
    paths.retain(|path| keep(path));
    paths.sort();
    Ok(paths)
}

fn read(path: &Path) -> Result<String, LoadError> {
    fs::read_to_string(path).map_err(|source| LoadError::Io {
        path: path.to_owned(),
        source,
    })
}

/// A file a mod may do without.
fn read_if_there(path: &Path) -> Result<Option<String>, LoadError> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(source) => Err(LoadError::Io {
            path: path.to_owned(),
            source,
        }),
    }
}
