//! How a quest counts: the count that completes it, and which of the token counters
//! (`CBehaviorTokenCounter`) that come with a talent, or with the hero, is the quest's.
//!
//! A running match shows its counters only by the index of their type among the behaviors
//! the game loaded, which moves with every patch, and by what they came with. So a
//! counter is told apart by how far its type is past the first of those that came along.
//! The order here is the game's but for a few behaviors that files not read here refer to
//! (three of the five of Varian's High King's Quest come thousands earlier), whose rank
//! still holds.

use crate::catalog::Catalog;
use crate::data::{GameData, LookupError};
use crate::formula::DataRef;
use crate::hero::Hero;
use crate::node::Node;
use crate::path::FieldPath;
use crate::tooltip::Rendered;

/// The class of the counters.
const TOKEN_COUNTER: &str = "CBehaviorTokenCounter";

/// The most a counter counts to when the data does not say: the engine's own, seen in the
/// rejoin saves (Hanzo's Target Practice, one for each enemy hero).
const DEFAULT_MOST: f64 = 5.0;

/// From here on a counter's most is how the data says that it never ends (1000, 9001,
/// 65535 …), unless the quest's text names it: Jaina's Frostbite does end at 30000.
const ENDLESS: f64 = 1000.0;

/// How a quest counts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Counting {
    /// What completes it; `None` for a quest without an end.
    pub goal: Option<Goal>,
    /// Which counter is its.
    pub place: Place,
}

/// The count that completes a quest.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Goal {
    /// The count.
    pub count: f64,
    /// What the count does there.
    pub kind: GoalKind,
}

/// What a quest's count does at its goal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoalKind {
    /// It stays: the quest is done for good.
    Final,
    /// It goes on.
    Passed,
    /// It starts there and falls: a gambit, which every death makes worse.
    Gambit,
}

/// Where a counter is among those that came along with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    /// What they came with.
    pub source: Source,
    /// How many behaviors the data lists from the first of them to it.
    pub offset: usize,
    /// How many of them come before it.
    pub rank: usize,
    /// How many of them there are.
    pub of: usize,
}

/// What a counter comes with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// The talent whose quest it is.
    Talent,
    /// The hero: a talent may go by the count of a quest the hero has anyway (Nazeebo's
    /// Vile Infection).
    Hero,
}

impl Counting {
    /// How the quest of `talent` counts, whose counter is `counter` and whose description
    /// is `text`. `None` when the counter comes with neither the talent nor the hero.
    pub(crate) fn of_talent(
        data: &GameData,
        hero: &Hero,
        talent: &str,
        counter: &str,
        text: &Rendered,
    ) -> Result<Option<Self>, LookupError> {
        let added = data
            .definitions(Catalog::Talent, talent)?
            .iter()
            .flat_map(|definition| definition.children_named("RankArray"))
            .flat_map(|rank| rank.children_named("BehaviorArray"))
            .filter_map(|behavior| behavior.attribute("value"));
        if let Some(place) = place(data, Source::Talent, added, counter) {
            let goal = goal(data, counter, text)?;
            return Ok(Some(Self { goal, place }));
        }
        let Some(place) = place(data, Source::Hero, hero.behaviors(data), counter) else {
            return Ok(None);
        };
        // The counter's own end is the hero's quest's.
        let path = FieldPath::of(&[("QuestData", None), ("TargetCount", None)]);
        let count = data.number(&DataRef::new(Catalog::Talent, talent, path))?;
        let goal = (count > 0.0).then_some(Goal {
            count,
            kind: GoalKind::Passed,
        });
        Ok(Some(Self { goal, place }))
    }

    /// How the quest counts that `hero` has from the start, whose behavior is `counter`
    /// and whose description is `text`. `None` when that is no counter.
    pub(crate) fn of_hero(
        data: &GameData,
        hero: &Hero,
        counter: &str,
        text: &Rendered,
    ) -> Result<Option<Self>, LookupError> {
        let Some(place) = place(data, Source::Hero, hero.behaviors(data), counter) else {
            return Ok(None);
        };
        let goal = goal(data, counter, text)?;
        Ok(Some(Self { goal, place }))
    }
}

/// Where `counter` is among the token counters of `behaviors`.
fn place<'a>(
    data: &GameData,
    source: Source,
    behaviors: impl Iterator<Item = &'a str>,
    counter: &str,
) -> Option<Place> {
    let mut positions: Vec<usize> = behaviors
        .filter(|id| is_counter(data, id))
        .filter_map(|id| data.position(id))
        .collect();
    positions.sort_unstable();
    positions.dedup();
    let position = data.position(counter)?;
    let rank = positions.binary_search(&position).ok()?;
    let first = *positions.first()?;
    Some(Place {
        source,
        offset: position - first,
        rank,
        of: positions.len(),
    })
}

fn is_counter(data: &GameData, id: &str) -> bool {
    data.definitions(Catalog::Behavior, id)
        .ok()
        .and_then(<[Node]>::first)
        .is_some_and(|definition| definition.name() == TOKEN_COUNTER)
}

/// The count that completes the quest `counter` counts and `text` describes.
fn goal(data: &GameData, counter: &str, text: &Rendered) -> Result<Option<Goal>, LookupError> {
    let field = |name| {
        data.text(Catalog::Behavior, counter, &FieldPath::named(name))?
            .map(|value| data.value_of(&value))
            .transpose()
    };
    let most = field("Max")?.unwrap_or(DEFAULT_MOST);
    for condition in data
        .definitions(Catalog::Behavior, counter)?
        .iter()
        .flat_map(|definition| definition.children_named("ConditionalEvents"))
    {
        let Some(count) = condition.attribute("CompareValue") else {
            continue;
        };
        let mut events = condition.children_named("Event");
        let completes = events
            .clone()
            .any(|event| event.attribute("EventId") == Some("QuestComplete"));
        // At exactly this count, once and without a word: the count is then set to the
        // most, which stands for the whole reward (Auriel's Increasing Clarity).
        let sets = condition.attribute("Compare").is_none()
            && events.all(|event| event.attribute("EventId").is_none());
        if completes || sets {
            return Ok(Some(Goal {
                count: data.value_of(count)?,
                kind: if completes {
                    GoalKind::Passed
                } else {
                    GoalKind::Final
                },
            }));
        }
    }
    let kind = match field("Init")? {
        Some(start) if start >= most => GoalKind::Gambit,
        _ => GoalKind::Final,
    };
    Ok((most < ENDLESS || text.names(most)).then_some(Goal { count: most, kind }))
}
