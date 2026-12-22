//! A tooltip's markup: text with colours (`<c val="#TooltipNumbers">`), font styles
//! (`<s val="…">`), line breaks (`<n/>`), values (`<d ref="…"/>`, `<d const="…"/>`,
//! `<d score="…"/>`) and images (`<img/>`).
//!
//! The game reads it loosely and so does this: a closing tag that closes nothing is
//! ignored (fifteen talents have one too many `</c>`), a tag left open ends with the text,
//! `</n>` is a line break as well as `<n/>` (Muradin's Storm Bolt), and attributes need no space between them (`width="20"height="22"`).

use std::fmt;
use std::str::FromStr;

use crate::number::{Precision, PrecisionError};
use crate::scan::Cursor;

/// A tooltip's text, parsed.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Markup(Box<[Piece]>);

/// One piece of [`Markup`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Piece {
    /// Plain text.
    Text(Box<str>),
    /// `<n/>`, or `</n>`.
    Newline,
    /// `<c val="…">…</c>`: `color` is a colour constant (`#TooltipNumbers`) or hex digits.
    Color {
        /// The `val` attribute.
        color: Box<str>,
        /// What is drawn in that colour.
        content: Markup,
    },
    /// `<s val="…">…</s>`: text in a named font style.
    Style {
        /// The style's name.
        name: Box<str>,
        /// What is drawn in that style.
        content: Markup,
    },
    /// `<d ref="…"/>`, `<d const="…"/>` or `<d score="…"/>`: a number.
    Value(ValueTag),
    /// `<img path="…"/>`.
    Image {
        /// The image's path (`@UI/StormTalentInTextQuestIcon`).
        path: Box<str>,
    },
}

/// A `<d/>` tag: where its number comes from and how it is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValueTag {
    source: ValueSource,
    precision: Option<Precision>,
}

/// Where a [`ValueTag`]'s number comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValueSource {
    /// A formula over the data, still to be parsed: one malformed formula then costs its
    /// own number, not the whole tooltip.
    Formula(Box<str>),
    /// A data constant (`$YrelSacredGroundArmorBonus`).
    Constant(Box<str>),
    /// A statistic of the running match (`GenericHeroRealScoreValue1`: the damage Genji
    /// has deflected), which only the game in a match knows.
    Statistic(Box<str>),
}

/// Why a string is not [`Markup`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum MarkupError {
    /// A tag that does not end.
    #[error("the tag at byte {at} has no `>`")]
    Unterminated {
        /// Where the tag starts.
        at: usize,
    },
    /// A tag whose name or attributes cannot be read.
    #[error("the tag at byte {at} is malformed")]
    Malformed {
        /// Where the tag starts.
        at: usize,
    },
    /// A tag the game's tooltips do not use.
    #[error("unknown tag <{name}> at byte {at}")]
    UnknownTag {
        /// Where the tag starts.
        at: usize,
        /// Its name.
        name: Box<str>,
    },
    /// A tag without the attribute it needs.
    #[error("the <{tag}> at byte {at} has no {attribute}")]
    Missing {
        /// Where the tag starts.
        at: usize,
        /// The tag.
        tag: &'static str,
        /// The attribute it lacks.
        attribute: &'static str,
    },
    /// A value's precision is not a digit.
    #[error(transparent)]
    Precision(#[from] PrecisionError),
}

impl Markup {
    /// The pieces, in reading order.
    #[must_use]
    pub fn pieces(&self) -> &[Piece] {
        &self.0
    }
}

impl ValueTag {
    /// Where the number comes from.
    #[must_use]
    pub fn source(&self) -> &ValueSource {
        &self.source
    }

    /// How many decimals it shows: none unless the tag says.
    #[must_use]
    pub fn precision(&self) -> Precision {
        self.precision.unwrap_or_default()
    }
}

/// A tag that wraps content, while it is open.
struct Open {
    kind: Wrap,
    value: Box<str>,
    pieces: Vec<Piece>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Wrap {
    Color,
    Style,
}

impl Open {
    fn close(self) -> Piece {
        let content = Markup(self.pieces.into());
        match self.kind {
            Wrap::Color => Piece::Color {
                color: self.value,
                content,
            },
            Wrap::Style => Piece::Style {
                name: self.value,
                content,
            },
        }
    }
}

/// The open tags, innermost last, over the top level.
#[derive(Default)]
struct Tree {
    open: Vec<Open>,
    top: Vec<Piece>,
}

impl Tree {
    fn push(&mut self, piece: Piece) {
        match self.open.last_mut() {
            Some(open) => open.pieces.push(piece),
            None => self.top.push(piece),
        }
    }

    /// Closes the innermost open `kind`, and whatever is open inside it; nothing when
    /// no `kind` is open.
    fn close(&mut self, kind: Wrap) {
        let Some(at) = self.open.iter().rposition(|open| open.kind == kind) else {
            return;
        };
        // Each closes into the one around it, the outermost into what stays open.
        let mut closing = self.open.split_off(at);
        while let Some(open) = closing.pop() {
            match closing.last_mut() {
                Some(outer) => outer.pieces.push(open.close()),
                None => self.push(open.close()),
            }
        }
    }

    fn finish(mut self) -> Markup {
        while let Some(open) = self.open.pop() {
            self.push(open.close());
        }
        Markup(self.top.into())
    }
}

impl FromStr for Markup {
    type Err = MarkupError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mut cursor = Cursor::new(text);
        let mut tree = Tree::default();
        while cursor.peek().is_some() {
            let plain = cursor.take_while(|c| c != '<');
            if !plain.is_empty() {
                tree.push(Piece::Text(plain.into()));
            }
            if cursor.peek().is_some() {
                tag(&mut cursor, &mut tree)?;
            }
        }
        Ok(tree.finish())
    }
}

/// Reads the tag at the cursor (its `<`) into the tree.
fn tag(cursor: &mut Cursor<'_>, tree: &mut Tree) -> Result<(), MarkupError> {
    let at = cursor.pos();
    cursor.bump();
    if cursor.eat("/") {
        let name = cursor.take_while(|c| c != '>');
        if !cursor.eat(">") {
            return Err(MarkupError::Unterminated { at });
        }
        match name.trim().to_ascii_lowercase().as_str() {
            "c" => tree.close(Wrap::Color),
            "s" => tree.close(Wrap::Style),
            "n" => tree.push(Piece::Newline),
            // Anything else closes nothing.
            _ => {}
        }
        return Ok(());
    }
    let name = cursor.take_while(|c| c.is_ascii_alphabetic());
    let attributes = attributes(cursor, at)?;
    let get = |wanted: &str| {
        attributes
            .iter()
            .find(|attribute| attribute.name.eq_ignore_ascii_case(wanted))
            .map(|attribute| attribute.value)
    };
    let missing = |tag, attribute| MarkupError::Missing { at, tag, attribute };
    let wrap = |kind| {
        get("val")
            .map(|value| Open {
                kind,
                value: value.into(),
                pieces: Vec::new(),
            })
            .ok_or(missing(if kind == Wrap::Color { "c" } else { "s" }, "val"))
    };
    match name.to_ascii_lowercase().as_str() {
        "n" => tree.push(Piece::Newline),
        "c" | "s" => {
            let open = wrap(if name.eq_ignore_ascii_case("c") {
                Wrap::Color
            } else {
                Wrap::Style
            })?;
            if attributes.closed {
                tree.push(open.close());
            } else {
                tree.open.push(open);
            }
        }
        "d" => {
            let source = match (get("ref"), get("const"), get("score")) {
                (Some(formula), _, _) => ValueSource::Formula(formula.into()),
                (None, Some(name), _) => ValueSource::Constant(name.into()),
                (None, None, Some(name)) => ValueSource::Statistic(name.into()),
                (None, None, None) => return Err(missing("d", "ref, const or score")),
            };
            let precision = get("precision").map(str::parse).transpose()?;
            tree.push(Piece::Value(ValueTag { source, precision }));
        }
        "img" => {
            let path = get("path").ok_or(missing("img", "path"))?;
            tree.push(Piece::Image { path: path.into() });
        }
        "" => return Err(MarkupError::Malformed { at }),
        _ => {
            return Err(MarkupError::UnknownTag {
                at,
                name: name.into(),
            });
        }
    }
    Ok(())
}

struct Attribute<'a> {
    name: &'a str,
    value: &'a str,
}

/// A tag's attributes, and whether it closed itself (`/>`).
struct Attributes<'a> {
    list: Vec<Attribute<'a>>,
    closed: bool,
}

impl<'a> std::ops::Deref for Attributes<'a> {
    type Target = [Attribute<'a>];

    fn deref(&self) -> &Self::Target {
        &self.list
    }
}

fn attributes<'a>(cursor: &mut Cursor<'a>, at: usize) -> Result<Attributes<'a>, MarkupError> {
    let mut list = Vec::new();
    loop {
        cursor.skip_space();
        if cursor.eat("/>") {
            return Ok(Attributes { list, closed: true });
        }
        if cursor.eat(">") {
            return Ok(Attributes {
                list,
                closed: false,
            });
        }
        if cursor.peek().is_none() {
            return Err(MarkupError::Unterminated { at });
        }
        let name = cursor.take_while(|c| c.is_ascii_alphanumeric());
        cursor.skip_space();
        if name.is_empty() || !cursor.eat("=") {
            return Err(MarkupError::Malformed { at });
        }
        cursor.skip_space();
        let value = cursor.quoted().ok_or(MarkupError::Malformed { at })?;
        list.push(Attribute { name, value });
    }
}

/// An attribute in the quotes its value allows.
fn attribute(f: &mut fmt::Formatter<'_>, name: &str, value: &str) -> fmt::Result {
    let quote = if value.contains('"') { '\'' } else { '"' };
    write!(f, " {name}={quote}{value}{quote}")
}

impl fmt::Display for Markup {
    /// The markup in a canonical form: lower-case names, only the attributes kept, and
    /// every tag closed.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for piece in self.pieces() {
            match piece {
                Piece::Text(text) => f.write_str(text)?,
                Piece::Newline => f.write_str("<n/>")?,
                Piece::Color { color, content } => {
                    f.write_str("<c")?;
                    attribute(f, "val", color)?;
                    write!(f, ">{content}</c>")?;
                }
                Piece::Style { name, content } => {
                    f.write_str("<s")?;
                    attribute(f, "val", name)?;
                    write!(f, ">{content}</s>")?;
                }
                Piece::Value(tag) => {
                    f.write_str("<d")?;
                    match &tag.source {
                        ValueSource::Formula(formula) => attribute(f, "ref", formula)?,
                        ValueSource::Constant(name) => attribute(f, "const", name)?,
                        ValueSource::Statistic(name) => attribute(f, "score", name)?,
                    }
                    if let Some(precision) = tag.precision {
                        attribute(f, "precision", &precision.digits().to_string())?;
                    }
                    f.write_str("/>")?;
                }
                Piece::Image { path } => {
                    f.write_str("<img")?;
                    attribute(f, "path", path)?;
                    f.write_str("/>")?;
                }
            }
        }
        Ok(())
    }
}
