//! The game's data catalogs: entries that inherit their fields, and constants.
//!
//! An entry's field is found in its own definitions, the latest first (a later mod
//! overrides what it sets and keeps the rest), then in its parent's (`parent="…"`), and
//! at the root of that chain in its class's default (an id-less `default="1"` element). A
//! field set nowhere holds the engine's default, zero.

use std::collections::HashMap;

use crate::catalog::Catalog;
use crate::constant::{ConstantError, ConstantExpr};
use crate::formula::DataRef;
use crate::node::{Node, TooDeep};
use crate::path::{FieldPath, Segment};

/// How long a parent chain may be before it counts as a cycle: the game's are a few
/// entries long.
const MAX_PARENTS: usize = 64;

/// How deep constants may refer to constants.
const MAX_CONSTANT_DEPTH: usize = 32;

/// The game's vitals, the enumeration a numeric index means where an array is indexed by
/// vital name (`VitalFractionMax[0]` against `index="Life"`).
const VITALS: [&str; 3] = ["Life", "Shields", "Energy"];

/// The catalogs read so far.
#[derive(Debug, Default)]
pub struct GameData {
    catalogs: HashMap<Catalog, HashMap<Box<str>, Entry>>,
    /// Each class's id-less default entry, by class (`CEffectDamage`).
    defaults: HashMap<Box<str>, Vec<Node>>,
    constants: HashMap<Box<str>, Constant>,
    /// Each behavior's place in the order the game gives them their indices in: that of
    /// the files, and in each first those it defines, then those it only refers to.
    behaviors: HashMap<Box<str>, usize>,
}

/// Why a catalog file cannot be read.
#[derive(Debug, thiserror::Error)]
pub enum CatalogFileError {
    /// The file is not well-formed XML.
    #[error("malformed XML: {0}")]
    Xml(#[from] roxmltree::Error),
    /// Elements nest deeper than any game file does.
    #[error("elements nest too deep")]
    TooDeep,
}

/// Why a field or constant has no value.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LookupError {
    /// No such entry in the catalog (the one asked for or a parent).
    #[error("no {catalog} entry {id:?}")]
    UnknownEntry {
        /// The catalog.
        catalog: Catalog,
        /// The missing entry.
        id: Box<str>,
    },
    /// The entry's parents lead back to it.
    #[error("the parents of {catalog} entry {id:?} go round in a circle")]
    ParentCycle {
        /// The catalog.
        catalog: Catalog,
        /// The entry asked for.
        id: Box<str>,
    },
    /// The field holds something other than a number.
    #[error("{0:?} is not a number")]
    NotANumber(Box<str>),
    /// No such constant.
    #[error("no constant {0:?}")]
    UnknownConstant(Box<str>),
    /// A constant's expression is malformed.
    #[error(transparent)]
    Constant(#[from] ConstantError),
    /// Constants refer to constants deeper than [`MAX_CONSTANT_DEPTH`]: a cycle.
    #[error("constants refer to each other in a circle")]
    TooDeep,
}

#[derive(Debug)]
struct Entry {
    /// Every definition, in load order.
    definitions: Vec<Node>,
}

#[derive(Debug)]
struct Constant {
    value: Box<str>,
    expression: bool,
}

impl Entry {
    fn class(&self) -> &str {
        self.definitions.first().map_or("", Node::name)
    }

    fn parent(&self) -> Option<&str> {
        self.definitions
            .iter()
            .rev()
            .find_map(|definition| definition.attribute("parent"))
    }

    fn field(&self, path: &FieldPath) -> Option<&str> {
        latest(&self.definitions, path)
    }
}

/// The field in the latest of `definitions` that sets it.
fn latest<'a>(definitions: &'a [Node], path: &FieldPath) -> Option<&'a str> {
    definitions
        .iter()
        .rev()
        .find_map(|definition| lookup(definition, path))
}

/// A field inside one definition. Below the entry, a segment may name an attribute
/// (`MultiplicativeModifierArray[X].Modifier`) as well as a child; a leaf element holds
/// its value in `value`.
fn lookup<'a>(entry: &'a Node, path: &FieldPath) -> Option<&'a str> {
    let mut node = entry;
    let segments = path.segments();
    for (i, segment) in segments.iter().enumerate() {
        if !std::ptr::eq(node, entry)
            && segment.index().is_none()
            && let Some(value) = node.attribute(segment.name())
        {
            return (i + 1 == segments.len()).then_some(value);
        }
        node = child(node, segment)?;
    }
    node.attribute("value")
}

/// The element a segment names: by its `index` attribute where the array has them (a
/// number then meaning a vital), else by position; without an index, the element itself
/// or the array's first.
fn child<'a>(node: &'a Node, segment: &Segment) -> Option<&'a Node> {
    let mut same = node.children_named(segment.name());
    let Some(index) = segment.index() else {
        return same
            .clone()
            .find(|child| matches!(child.attribute("index"), None | Some("0")))
            .or_else(|| same.next());
    };
    let position = index.parse::<usize>().ok();
    if same.clone().any(|child| child.attribute("index").is_some()) {
        let vital = position.and_then(|n| VITALS.get(n)).copied();
        return same.find(|child| {
            child
                .attribute("index")
                .is_some_and(|name| name.eq_ignore_ascii_case(index) || Some(name) == vital)
        });
    }
    same.nth(position?)
}

impl GameData {
    /// Adds a catalog file's entries and constants after those added before, which it
    /// overrides field by field.
    ///
    /// # Errors
    ///
    /// When the file is not well-formed XML or nests too deep; nothing of it is added then.
    pub fn add_catalog(&mut self, xml: &str) -> Result<(), CatalogFileError> {
        let document = roxmltree::Document::parse(xml)?;
        for element in document
            .root_element()
            .children()
            .filter(roxmltree::Node::is_element)
        {
            let class = element.tag_name().name();
            if class == "const" {
                if let (Some(id), Some(value)) =
                    (element.attribute("id"), element.attribute("value"))
                {
                    let expression = element.attribute("evaluateAsExpression") == Some("1");
                    self.constants.insert(
                        id.into(),
                        Constant {
                            value: value.into(),
                            expression,
                        },
                    );
                }
                continue;
            }
            let Some(catalog) = Catalog::of_class(class) else {
                continue;
            };
            let node = Node::from_xml(element).map_err(|TooDeep| CatalogFileError::TooDeep)?;
            match element.attribute("id") {
                Some(id) => {
                    if catalog == Catalog::Behavior {
                        self.place_behavior(id);
                    }
                    let entries = self.catalogs.entry(catalog).or_default();
                    entries
                        .entry(id.into())
                        .or_insert_with(|| Entry {
                            definitions: Vec::new(),
                        })
                        .definitions
                        .push(node);
                }
                None if element.attribute("default") == Some("1") => {
                    self.defaults.entry(class.into()).or_default().push(node);
                }
                None => {}
            }
        }
        // `Reference="Behavior,XalatathVoidVolleyQuestTokenCounter,Min"`: the shared data
        // refers to a behavior that a hero's mod defines much later.
        for reference in document
            .descendants()
            .filter_map(|element| element.attribute("Reference"))
        {
            let mut parts = reference.split(',');
            if parts.next() == Some(Catalog::Behavior.name())
                && let Some(id) = parts.next()
            {
                self.place_behavior(id);
            }
        }
        Ok(())
    }

    /// Gives the behavior `id` the next place, if it has none yet.
    fn place_behavior(&mut self, id: &str) {
        if !self.behaviors.contains_key(id) {
            self.behaviors.insert(id.into(), self.behaviors.len());
        }
    }

    /// The place of the behavior `id` in the order the game loads them.
    pub(crate) fn position(&self, id: &str) -> Option<usize> {
        self.behaviors.get(id).copied()
    }

    /// A numeric field: `Effect,OrpheaDreadLineDamage,Amount`.
    ///
    /// # Errors
    ///
    /// When the entry or a parent is missing, the parents go round in a circle, or the
    /// value is neither a number nor a constant that computes.
    pub fn number(&self, field: &DataRef) -> Result<f64, LookupError> {
        match self.raw(field.catalog(), field.entry(), field.path())? {
            Some(value) => self.value(value, 0),
            None => Ok(0.0),
        }
    }

    /// A text field, `##id##` in it standing for the entry's id (the default button's
    /// `Button/Name/##id##`); `None` when the data sets it nowhere.
    ///
    /// # Errors
    ///
    /// When the entry or a parent is missing or the parents go round in a circle.
    pub fn text(
        &self,
        catalog: Catalog,
        id: &str,
        path: &FieldPath,
    ) -> Result<Option<String>, LookupError> {
        Ok(self
            .raw(catalog, id, path)?
            .map(|value| value.replace("##id##", id)))
    }

    /// The number that a field with the value `text` holds: `text` is one, or the name of
    /// a constant.
    pub(crate) fn value_of(&self, text: &str) -> Result<f64, LookupError> {
        self.value(text, 0)
    }

    /// A constant's value: `$YrelSacredGroundArmorBonus`.
    ///
    /// # Errors
    ///
    /// When the constant, or one it refers to, is missing or malformed, or they refer to
    /// each other in a circle.
    pub fn constant(&self, name: &str) -> Result<f64, LookupError> {
        self.constant_at(name, 0)
    }

    /// The ids of a catalog's entries, in no particular order.
    pub fn ids(&self, catalog: Catalog) -> impl Iterator<Item = &str> {
        self.catalogs
            .get(&catalog)
            .into_iter()
            .flat_map(|entries| entries.keys().map(|id| &**id))
    }

    /// An entry's definitions, in load order.
    pub(crate) fn definitions(&self, catalog: Catalog, id: &str) -> Result<&[Node], LookupError> {
        self.entry(catalog, id).map(|entry| &*entry.definitions)
    }

    fn entry(&self, catalog: Catalog, id: &str) -> Result<&Entry, LookupError> {
        self.catalogs
            .get(&catalog)
            .and_then(|entries| entries.get(id))
            .ok_or_else(|| LookupError::UnknownEntry {
                catalog,
                id: id.into(),
            })
    }

    fn raw(
        &self,
        catalog: Catalog,
        id: &str,
        path: &FieldPath,
    ) -> Result<Option<&str>, LookupError> {
        let mut current = id;
        for _ in 0..MAX_PARENTS {
            let entry = self.entry(catalog, current)?;
            if let Some(value) = entry.field(path) {
                return Ok(Some(value));
            }
            match entry.parent() {
                Some(parent) => current = parent,
                None => {
                    return Ok(self
                        .defaults
                        .get(entry.class())
                        .and_then(|defaults| latest(defaults, path)));
                }
            }
        }
        Err(LookupError::ParentCycle {
            catalog,
            id: id.into(),
        })
    }

    /// A value as the data writes it: a number, `$Constant` or `-$Constant`.
    fn value(&self, text: &str, depth: usize) -> Result<f64, LookupError> {
        let text = text.trim();
        if let Some(name) = text.strip_prefix('-').filter(|name| name.starts_with('$')) {
            return self.constant_at(name, depth).map(|value| -value);
        }
        if text.starts_with('$') {
            return self.constant_at(text, depth);
        }
        text.parse()
            .map_err(|_| LookupError::NotANumber(text.into()))
    }

    fn constant_at(&self, name: &str, depth: usize) -> Result<f64, LookupError> {
        if depth > MAX_CONSTANT_DEPTH {
            return Err(LookupError::TooDeep);
        }
        let constant = self
            .constants
            .get(name)
            .ok_or_else(|| LookupError::UnknownConstant(name.into()))?;
        if constant.expression {
            let expr: ConstantExpr = constant.value.parse()?;
            expr.evaluate(&mut |inner| self.constant_at(inner, depth + 1))
        } else {
            self.value(&constant.value, depth + 1)
        }
    }
}
