//! A tooltip's formula: `<d ref="Effect,OrpheaDreadLineDamage,Amount*100"/>`'s `ref`.
//!
//! The game keeps a running total from 0 and applies each term to it with the operator
//! written before it, strictly left to right: `1+X*100` is `(1+X)*100`, and the data is
//! written for that (with the usual precedence, seven talents would show negative
//! percentages). Parentheses group. There is no negation: of operators in a row the last
//! counts, so a leading `-X` is `0-X`, and Anduin's `(1-X)*-1` with X = -60 is 61 - 1, the
//! 60 its tooltip shows in the game. A term with no operator before it takes the one
//! before (Gazlowe's `100(100*X)` adds), a `,` after a reference, a `.` before its field
//! and a `)` that closes nothing are read past: each of the game's formulas with such a
//! slip then reads as its tooltip means it. A counter of the running match
//! (`$BehaviorStackCount:…$`) is not in the data: a formula that reads one cannot be
//! computed outside the game. A formula may hold another value tag, `[d ref='…' precision='…'/]`,
//! which is rounded at its own precision before it is used: Gall's volley of
//! `[d ref='Behavior,GallShadowboltVolleyCaster,Duration'/]*5` bolts lasts 3.875 seconds,
//! which shows as 4, so the tooltip says 20 bolts.

use std::fmt;
use std::str::FromStr;

use crate::catalog::{Catalog, CatalogError};
use crate::number::{Precision, PrecisionError};
use crate::path::{FieldPath, PathError};
use crate::scan::Cursor;

/// How deep terms may nest (parentheses, nested values): far more than the
/// game's data needs, and little enough that a hostile formula cannot exhaust the stack.
const MAX_DEPTH: usize = 64;

/// A parsed formula, ready to be evaluated against the game's data.
///
/// ```
/// use hots_data::formula::Formula;
/// let formula: Formula = "1 + Effect,Bonus,Modifier * 100".parse().unwrap();
/// assert_eq!(formula.evaluate(&mut |_| Ok::<_, ()>(0.5)), Ok(150.0));
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Formula {
    /// Never empty: a formula has a term.
    steps: Box<[Step]>,
}

/// A field of a catalog entry: `Effect,OrpheaDreadLineDamage,Amount`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DataRef {
    catalog: Catalog,
    entry: Box<str>,
    path: FieldPath,
}

/// Why a string is not a [`Formula`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum FormulaError {
    /// The text ends where a term or a `)` should come.
    #[error("the formula ends early")]
    UnexpectedEnd,
    /// A character that cannot come where it stands.
    #[error("unexpected {found:?} at byte {at}")]
    Unexpected {
        /// Its byte offset in the formula it was found in.
        at: usize,
        /// The character.
        found: char,
    },
    /// A reference to a catalog formulas do not read.
    #[error(transparent)]
    Catalog(#[from] CatalogError),
    /// A reference whose field path is malformed.
    #[error(transparent)]
    Path(#[from] PathError),
    /// A nested value's precision is not a digit.
    #[error(transparent)]
    Precision(#[from] PrecisionError),
    /// A nested value tag without its formula.
    #[error("a nested value has no `ref`")]
    NestedWithoutRef,
    /// Terms nest deeper than [`MAX_DEPTH`].
    #[error("the formula nests deeper than {MAX_DEPTH} levels")]
    TooDeep,
    /// Digits that do not make a number.
    #[error("{0:?} is not a number")]
    Number(Box<str>),
    /// The formula reads a counter of the running match (`$BehaviorStackCount:…$`), which
    /// only the game in a match knows.
    #[error("reads {0:?}, a statistic of the running match")]
    Statistic(Box<str>),
}

/// Whether a reference reads past the slips the game's formulas make.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Slips {
    /// Inside a formula, as the game does.
    ReadPast,
    /// A reference on its own is written by us: as it should be.
    Refuse,
}

/// A term and the operator that applies it to the total.
#[derive(Debug, Clone, PartialEq)]
struct Step {
    op: Op,
    term: Term,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Add,
    Sub,
    Mul,
    Div,
}

#[derive(Debug, Clone, PartialEq)]
enum Term {
    Number(f64),
    Ref(DataRef),
    Group(Box<Formula>),
    Rounded {
        formula: Box<Formula>,
        precision: Precision,
    },
}

impl Formula {
    /// The formula's value, each reference's value given by `resolve`.
    ///
    /// # Errors
    ///
    /// The first error `resolve` returns.
    pub fn evaluate<E>(
        &self,
        resolve: &mut impl FnMut(&DataRef) -> Result<f64, E>,
    ) -> Result<f64, E> {
        self.steps.iter().try_fold(0.0, |total, step| {
            Ok(step.op.apply(total, step.term.evaluate(resolve)?))
        })
    }

    /// Every reference the formula reads, nested values' included, in reading order.
    pub fn refs(&self) -> impl Iterator<Item = &DataRef> {
        let mut refs = Vec::new();
        self.collect_refs(&mut refs);
        refs.into_iter()
    }

    fn collect_refs<'a>(&'a self, refs: &mut Vec<&'a DataRef>) {
        for step in &self.steps {
            step.term.collect_refs(refs);
        }
    }
}

impl Term {
    fn evaluate<E>(&self, resolve: &mut impl FnMut(&DataRef) -> Result<f64, E>) -> Result<f64, E> {
        Ok(match self {
            Self::Number(value) => *value,
            Self::Ref(data) => resolve(data)?,
            Self::Group(formula) => formula.evaluate(resolve)?,
            Self::Rounded { formula, precision } => precision.round(formula.evaluate(resolve)?),
        })
    }

    fn collect_refs<'a>(&'a self, refs: &mut Vec<&'a DataRef>) {
        match self {
            Self::Number(_) => {}
            Self::Ref(data) => refs.push(data),
            Self::Group(formula) | Self::Rounded { formula, .. } => formula.collect_refs(refs),
        }
    }
}

impl Op {
    fn apply(self, left: f64, right: f64) -> f64 {
        match self {
            Self::Add => left + right,
            Self::Sub => left - right,
            Self::Mul => left * right,
            Self::Div => left / right,
        }
    }
}

impl DataRef {
    /// The field `path` of `catalog`'s entry `entry`.
    #[must_use]
    pub fn new(catalog: Catalog, entry: &str, path: FieldPath) -> Self {
        Self {
            catalog,
            entry: entry.into(),
            path,
        }
    }

    /// The catalog the entry is in.
    #[must_use]
    pub fn catalog(&self) -> Catalog {
        self.catalog
    }

    /// The entry's id.
    #[must_use]
    pub fn entry(&self) -> &str {
        &self.entry
    }

    /// The field inside the entry.
    #[must_use]
    pub fn path(&self) -> &FieldPath {
        &self.path
    }
}

impl fmt::Display for DataRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{},{}", self.catalog, self.entry, self.path)
    }
}

impl FromStr for DataRef {
    type Err = FormulaError;

    /// One reference and nothing else: `Effect,OrpheaDreadLineDamage,Amount`.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mut parser = Parser {
            cursor: Cursor::new(text),
            depth: 0,
        };
        let data = parser.reference(Slips::Refuse)?;
        match parser.cursor.peek() {
            None => Ok(data),
            Some(found) => Err(parser.unexpected(found)),
        }
    }
}

impl FromStr for Formula {
    type Err = FormulaError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Parser {
            cursor: Cursor::new(text),
            depth: 0,
        }
        .whole()
    }
}

/// Whether a formula stands on its own or inside parentheses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Level {
    Top,
    Group,
}

/// A recursive-descent reader over one formula's text.
struct Parser<'a> {
    cursor: Cursor<'a>,
    depth: usize,
}

impl Parser<'_> {
    /// A formula that takes the whole text.
    fn whole(mut self) -> Result<Formula, FormulaError> {
        let formula = self.formula(Level::Top)?;
        self.cursor.skip_space();
        match self.cursor.peek() {
            None => Ok(formula),
            Some(found) => Err(self.unexpected(found)),
        }
    }

    fn formula(&mut self, level: Level) -> Result<Formula, FormulaError> {
        let mut steps = Vec::new();
        let mut op = Op::Add;
        loop {
            // Of the operators before a term the last counts; with none, the one before.
            while let Some(next) = self.op() {
                op = next;
            }
            steps.push(Step {
                op,
                term: self.term()?,
            });
            self.cursor.skip_space();
            while level == Level::Top && self.cursor.eat(")") {
                // Closes nothing: read on.
                self.cursor.skip_space();
            }
            if !self.cursor.peek().is_some_and(continues) {
                return Ok(Formula {
                    steps: steps.into(),
                });
            }
        }
    }

    fn op(&mut self) -> Option<Op> {
        self.cursor.skip_space();
        let op = match self.cursor.peek()? {
            '+' => Op::Add,
            '-' => Op::Sub,
            '*' => Op::Mul,
            '/' => Op::Div,
            _ => return None,
        };
        self.cursor.bump();
        Some(op)
    }

    fn term(&mut self) -> Result<Term, FormulaError> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(FormulaError::TooDeep);
        }
        let term = self.term_here();
        self.depth -= 1;
        term
    }

    fn term_here(&mut self) -> Result<Term, FormulaError> {
        self.cursor.skip_space();
        match self.cursor.peek().ok_or(FormulaError::UnexpectedEnd)? {
            '(' => {
                self.cursor.bump();
                let formula = self.formula(Level::Group)?;
                self.expect(')')?;
                Ok(Term::Group(Box::new(formula)))
            }
            '[' => self.nested(),
            '$' => {
                self.cursor.bump();
                let statistic = self.cursor.take_while(|c| c != '$');
                if !self.cursor.eat("$") {
                    return Err(FormulaError::UnexpectedEnd);
                }
                Err(FormulaError::Statistic(statistic.into()))
            }
            c if c.is_ascii_digit() || c == '.' => self.number(),
            c if c.is_ascii_alphabetic() => {
                let data = self.reference(Slips::ReadPast)?;
                // Read past: one of Zul'jin's references ends in one.
                self.cursor.eat(",");
                Ok(Term::Ref(data))
            }
            found => Err(self.unexpected(found)),
        }
    }

    fn number(&mut self) -> Result<Term, FormulaError> {
        let digits = self.cursor.take_while(|c| c.is_ascii_digit() || c == '.');
        digits
            .parse()
            .map(Term::Number)
            .map_err(|_| FormulaError::Number(digits.into()))
    }

    /// `Catalog,Entry,Path`: entry ids may hold any character but separators and
    /// brackets (`Zul'jinAmaniRageAmaniHide`).
    fn reference(&mut self, slips: Slips) -> Result<DataRef, FormulaError> {
        let catalog: Catalog = self
            .cursor
            .take_while(|c| c.is_ascii_alphabetic())
            .parse()?;
        self.expect(',')?;
        let entry = self
            .cursor
            .take_while(|c| !(c == ',' || c.is_whitespace() || "()[]".contains(c)));
        if entry.is_empty() {
            return Err(self
                .cursor
                .peek()
                .map_or(FormulaError::UnexpectedEnd, |found| self.unexpected(found)));
        }
        self.expect(',')?;
        if slips == Slips::ReadPast {
            // One of Imperius's fields starts with one.
            self.cursor.eat(".");
        }
        let start = self.cursor.pos();
        loop {
            self.cursor
                .take_while(|c| c.is_ascii_alphanumeric() || c == '_');
            match self.cursor.peek() {
                Some('[') => self.cursor.skip_past(']'),
                Some('.') => {
                    self.cursor.bump();
                }
                _ => break,
            }
        }
        let path = self.cursor.since(start).parse()?;
        Ok(DataRef {
            catalog,
            entry: entry.into(),
            path,
        })
    }

    /// `[d ref='…' precision='…' player='…'/]`.
    fn nested(&mut self) -> Result<Term, FormulaError> {
        let open = self.cursor.pos();
        if !self.cursor.eat("[d") {
            return Err(self.unexpected('['));
        }
        let (mut formula, mut precision) = (None, Precision::default());
        loop {
            self.cursor.skip_space();
            if self.cursor.eat("/]") {
                break;
            }
            let name = self.cursor.take_while(|c| c.is_ascii_alphabetic());
            self.expect('=')?;
            let value = self.cursor.quoted().ok_or_else(|| {
                self.cursor
                    .peek()
                    .map_or(FormulaError::UnexpectedEnd, |found| self.unexpected(found))
            })?;
            match name.to_ascii_lowercase().as_str() {
                "ref" => {
                    let inner = Parser {
                        cursor: Cursor::new(value),
                        depth: self.depth,
                    };
                    formula = Some(inner.whole()?);
                }
                "precision" => precision = value.parse()?,
                // Whose data is read: there is only one data set here.
                "player" => {}
                _ => {
                    return Err(FormulaError::Unexpected {
                        at: open,
                        found: '[',
                    });
                }
            }
        }
        let formula = formula.ok_or(FormulaError::NestedWithoutRef)?;
        Ok(Term::Rounded {
            formula: Box::new(formula),
            precision,
        })
    }

    fn expect(&mut self, wanted: char) -> Result<(), FormulaError> {
        self.cursor.skip_space();
        match self.cursor.peek() {
            Some(found) if found == wanted => {
                self.cursor.bump();
                Ok(())
            }
            Some(found) => Err(self.unexpected(found)),
            None => Err(FormulaError::UnexpectedEnd),
        }
    }

    fn unexpected(&self, found: char) -> FormulaError {
        FormulaError::Unexpected {
            at: self.cursor.pos(),
            found,
        }
    }
}

/// Whether the formula goes on at `next`: an operator, or a term that takes the one before.
fn continues(next: char) -> bool {
    "+-*/([.".contains(next) || next.is_ascii_alphanumeric()
}
