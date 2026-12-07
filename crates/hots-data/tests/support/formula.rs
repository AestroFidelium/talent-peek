//! Formulas built from named terms, with the value the game's reading gives them: a
//! running total from 0, each term applied with the operator written before it; of several
//! in a row the last counts, and a term with none takes the one before.

use std::fmt::Write;

use bolero::{TypeGenerator, produce};
use hots_data::catalog::Catalog;
use hots_data::formula::DataRef;

/// A small whole number, written in decimal.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) struct Small(#[generator(0u16..=999)] pub(crate) u16);

/// One of three data references the resolver knows.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum RefSlot {
    Half,
    Three,
    MinusTwo,
}

impl RefSlot {
    pub(crate) fn text(self) -> &'static str {
        match self {
            Self::Half => "Effect,Half,Amount",
            Self::Three => "Behavior,Three,Modification.UnifiedMoveSpeedFactor",
            Self::MinusTwo => "Talent,MinusTwo,AbilityModificationArray[0].Modifications[1].Value",
        }
    }

    pub(crate) fn value(self) -> f64 {
        match self {
            Self::Half => 0.5,
            Self::Three => 3.0,
            Self::MinusTwo => -2.0,
        }
    }

    /// What the resolver answers for a reference, by its entry.
    pub(crate) fn resolve(data: &DataRef) -> Result<f64, String> {
        [Self::Half, Self::Three, Self::MinusTwo]
            .into_iter()
            .find(|slot| slot.text().split(',').nth(1) == Some(data.entry()))
            .filter(|slot| {
                Some(data.catalog())
                    == slot
                        .text()
                        .split(',')
                        .next()
                        .and_then(|c| c.parse::<Catalog>().ok())
            })
            .map(RefSlot::value)
            .ok_or_else(|| format!("unknown {}", data.entry()))
    }
}

#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum OpScenario {
    Add,
    Sub,
    Mul,
    Div,
}

impl OpScenario {
    fn text(self) -> char {
        match self {
            Self::Add => '+',
            Self::Sub => '-',
            Self::Mul => '*',
            Self::Div => '/',
        }
    }

    fn apply(self, left: f64, right: f64) -> f64 {
        match self {
            Self::Add => left + right,
            Self::Sub => left - right,
            Self::Mul => left * right,
            Self::Div => left / right,
        }
    }
}

/// An operator and the number after it, inside parentheses.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct InnerStep {
    pub(crate) op: OpScenario,
    pub(crate) number: Small,
}

#[derive(Debug, Clone, TypeGenerator)]
pub(crate) enum TermScenario {
    Number(Small),
    Ref(RefSlot),
    Group {
        first: Small,
        #[generator(produce::<Vec<InnerStep>>().with().len(0usize..=3))]
        steps: Vec<InnerStep>,
    },
}

/// The operators written before a term.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) enum Ops {
    /// None: the operator before carries over (`100(…)` adds).
    Carried,
    One(OpScenario),
    /// Several in a row: the last counts (`*-1` subtracts).
    Run {
        #[generator(produce::<Vec<OpScenario>>().with().len(2usize..=3))]
        ops: Vec<OpScenario>,
    },
}

/// Operators and the term after them.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct Step {
    pub(crate) ops: Ops,
    pub(crate) term: TermScenario,
}

/// Whether operators stand apart from their terms.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum Spacing {
    Tight,
    Spaced,
}

#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct FormulaScenario {
    #[generator(produce::<Vec<Step>>().with().len(1usize..=7))]
    pub(crate) steps: Vec<Step>,
    pub(crate) spacing: Spacing,
}

impl FormulaScenario {
    /// The formula as a tooltip writes it.
    pub(crate) fn text(&self) -> String {
        let gap = match self.spacing {
            Spacing::Tight => "",
            Spacing::Spaced => " ",
        };
        let mut text = String::new();
        for (i, step) in self.steps.iter().enumerate() {
            match &step.ops {
                // Terms side by side need a space, or two numbers would read as one.
                Ops::Carried if i > 0 => text.push(' '),
                Ops::Carried => {}
                Ops::One(op) => write!(text, "{gap}{}{gap}", op.text()).unwrap(),
                Ops::Run { ops } => {
                    for op in ops {
                        write!(text, "{gap}{}", op.text()).unwrap();
                    }
                    text.push_str(gap);
                }
            }
            text.push_str(&term_text(&step.term, gap));
        }
        text
    }

    /// The game's reading: a running total from 0, parentheses first.
    pub(crate) fn value(&self) -> f64 {
        let mut op = OpScenario::Add;
        self.steps.iter().fold(0.0, |acc, step| {
            match &step.ops {
                Ops::Carried => {}
                Ops::One(one) => op = *one,
                Ops::Run { ops } => op = ops.last().copied().unwrap_or(op),
            }
            op.apply(acc, term_value(&step.term))
        })
    }
}

fn term_text(term: &TermScenario, gap: &str) -> String {
    match term {
        TermScenario::Number(n) => n.0.to_string(),
        TermScenario::Ref(slot) => slot.text().to_owned(),
        TermScenario::Group { first, steps } => {
            let mut text = format!("({gap}{}", first.0);
            for step in steps {
                write!(text, "{gap}{}{gap}{}", step.op.text(), step.number.0).unwrap();
            }
            text.push_str(gap);
            text.push(')');
            text
        }
    }
}

fn term_value(term: &TermScenario) -> f64 {
    match term {
        TermScenario::Number(n) => f64::from(n.0),
        TermScenario::Ref(slot) => slot.value(),
        TermScenario::Group { first, steps } => {
            steps.iter().fold(f64::from(first.0), |acc, step| {
                step.op.apply(acc, f64::from(step.number.0))
            })
        }
    }
}

/// Two results are the same number (NaN equals NaN: both came from the same operations).
pub(crate) fn same(left: f64, right: f64) -> bool {
    left.to_bits() == right.to_bits() || (left.is_nan() && right.is_nan())
}
