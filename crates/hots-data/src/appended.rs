//! The talents' texts a button adds to its tooltip once they are picked
//! (`TooltipAppender`): Uther's Holy Radiance says what Wave of Light changes in it.

use crate::catalog::Catalog;
use crate::data::{GameData, LookupError};
use crate::hero::Hero;
use crate::node::Node;
use crate::path::FieldPath;

/// How deep validators may combine others: the data's do once. It ends a circle.
const MAX_COMBINED: u8 = 4;

/// The talents of the hero's tree any of which adds the first one's text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Appended {
    /// The `CTalent` ids; never empty.
    pub talents: Vec<String>,
}

impl Appended {
    /// What `button` adds for the talents of `hero`'s tree, in the button's order. A text
    /// that needs a state of the running match beside a talent counts as brought by the
    /// talent. Left out are the texts no single talent brings, those that are no button's
    /// (`Text` alone: they tell states of the match), and those of a button that is none of
    /// the talents' own: the data has one such slip, Death Pact adding Gorefiend's Grasp.
    ///
    /// # Errors
    ///
    /// When there is no such button.
    pub(crate) fn of_button(
        data: &GameData,
        hero: &Hero,
        button: &str,
    ) -> Result<Vec<Self>, LookupError> {
        let mut faces: Vec<&str> = Vec::new();
        let mut appended = Vec::new();
        for appender in data
            .definitions(Catalog::Button, button)?
            .iter()
            .flat_map(|definition| definition.children_named("TooltipAppender"))
        {
            let (Some(validator), Some(face)) =
                (appender.attribute("Validator"), appender.attribute("Face"))
            else {
                continue;
            };
            // Two texts that differ by the match's state alone: the first.
            if faces.contains(&face) {
                continue;
            }
            let mut talents: Vec<String> = hero
                .talents()
                .filter(|talent| brings(data, validator, talent))
                .map(str::to_owned)
                .collect();
            let own = talents.iter().position(|talent| {
                data.text(Catalog::Talent, talent, &FieldPath::named("Face"))
                    .is_ok_and(|own| own.as_deref() == Some(face))
            });
            if let Some(own) = own {
                talents.swap(0, own);
                faces.push(face);
                appended.push(Self { talents });
            }
        }
        Ok(appended)
    }
}

/// Whether picking `talent` alone makes `validator` pass.
fn brings(data: &GameData, validator: &str, talent: &str) -> bool {
    let passes = |picked| passes(data, validator, picked, MAX_COMBINED);
    passes(Some(talent)) == Some(true) && passes(None) != Some(true)
}

/// Whether a validator passes for a player who picked just `picked`; `None` when that is
/// up to the running match, or the validator is not in the data.
fn passes(data: &GameData, validator: &str, picked: Option<&str>, depth: u8) -> Option<bool> {
    let definition = data
        .definitions(Catalog::Validator, validator)
        .ok()?
        .last()?;
    let text = |name| {
        data.text(Catalog::Validator, validator, &FieldPath::named(name))
            .ok()
            .flatten()
    };
    match definition.name() {
        "CValidatorPlayerTalent" => {
            let found = text("Value").as_deref() == picked && picked.is_some();
            Some(found == (text("Find").as_deref() == Some("1")))
        }
        "CValidatorCombine" => {
            let depth = depth.checked_sub(1)?;
            let all = text("Type").as_deref() == Some("And");
            combine(
                all,
                parts(definition).map(|part| passes(data, part, picked, depth)),
            )
        }
        _ => None,
    }
}

/// The validators a `CValidatorCombine` combines.
fn parts(combine: &Node) -> impl Iterator<Item = &str> {
    combine
        .children_named("CombineArray")
        .filter_map(|part| part.attribute("value"))
}

/// Whether all (or any) of the results pass, as far as the known ones tell: a state of the
/// match beside results that pass is taken to pass too; beside ones that do not it leaves
/// open whether any does.
fn combine(all: bool, results: impl Iterator<Item = Option<bool>>) -> Option<bool> {
    let (mut known, mut unknown) = (false, false);
    for result in results {
        match result {
            Some(passes) if passes != all => return Some(passes),
            Some(_) => known = true,
            None => unknown = true,
        }
    }
    (!unknown || (all && known)).then_some(all)
}
