//! Constant expressions, the game's prefix notation (`*($Base 2)`), built from named parts.

use bolero::{TypeGenerator, produce};

/// One of the constants the resolver knows.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum ConstSlot {
    Base,
    Radius,
}

impl ConstSlot {
    fn text(self) -> &'static str {
        match self {
            Self::Base => "$Base",
            Self::Radius => "$Unit_Radius2",
        }
    }

    fn value(self) -> f64 {
        match self {
            Self::Base => 80.0,
            Self::Radius => 0.75,
        }
    }

    /// The resolver's answer for a constant's name.
    pub(crate) fn resolve(name: &str) -> Result<f64, String> {
        [Self::Base, Self::Radius]
            .into_iter()
            .find(|slot| slot.text() == name)
            .map(Self::value)
            .ok_or_else(|| format!("unknown {name}"))
    }
}

/// A number literal: whole or with a fraction, either sign.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) struct Literal {
    #[generator(-999i16..=999)]
    hundredths: i16,
}

impl Literal {
    fn value(self) -> f64 {
        f64::from(self.hundredths) / 100.0
    }

    fn text(self) -> String {
        self.value().to_string()
    }
}

#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum FoldOp {
    Add,
    Sub,
    Mul,
    Div,
    Max,
    Min,
}

impl FoldOp {
    fn text(self) -> &'static str {
        match self {
            Self::Add => "+",
            Self::Sub => "-",
            Self::Mul => "*",
            Self::Div => "/",
            Self::Max => "max",
            Self::Min => "min",
        }
    }

    fn value(self, args: &[f64]) -> f64 {
        let (first, rest) = args.split_first().unwrap();
        match (self, rest.is_empty()) {
            (Self::Sub, true) => -first,
            (Self::Add, _) => args.iter().sum(),
            (Self::Mul, _) => args.iter().product(),
            (Self::Sub, false) => rest.iter().fold(*first, |acc, v| acc - v),
            (Self::Div, _) => rest.iter().fold(*first, |acc, v| acc / v),
            (Self::Max, _) => rest.iter().fold(*first, |acc, v| acc.max(*v)),
            (Self::Min, _) => rest.iter().fold(*first, |acc, v| acc.min(*v)),
        }
    }
}

#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum UnaryOp {
    Negate,
    Floor,
    Round,
    Sqrt,
}

impl UnaryOp {
    fn name(self) -> &'static str {
        match self {
            Self::Negate => "negate",
            Self::Floor => "floor",
            Self::Round => "round",
            Self::Sqrt => "sqrt",
        }
    }

    fn apply(self, value: f64) -> f64 {
        match self {
            Self::Negate => -value,
            Self::Floor => value.floor(),
            // Halves away from zero, as the tooltips round.
            Self::Round => value.round(),
            Self::Sqrt => value.sqrt(),
        }
    }
}

#[derive(Debug, Clone, TypeGenerator)]
pub(crate) enum Atom {
    Literal(Literal),
    Constant(ConstSlot),
}

impl Atom {
    fn text(&self) -> String {
        match self {
            Self::Literal(literal) => literal.text(),
            Self::Constant(slot) => slot.text().to_owned(),
        }
    }

    fn value(&self) -> f64 {
        match self {
            Self::Literal(literal) => literal.value(),
            Self::Constant(slot) => slot.value(),
        }
    }
}

#[derive(Debug, Clone, TypeGenerator)]
pub(crate) enum Operand {
    Atom(Atom),
    Unary {
        op: UnaryOp,
        arg: Atom,
    },
    Fold {
        op: FoldOp,
        #[generator(produce::<Vec<Atom>>().with().len(1usize..=3))]
        args: Vec<Atom>,
    },
}

impl Operand {
    fn text(&self) -> String {
        match self {
            Self::Atom(atom) => atom.text(),
            Self::Unary { op, arg } => format!("{}({})", op.name(), arg.text()),
            Self::Fold { op, args } => {
                format!(
                    "{}({})",
                    op.text(),
                    args.iter().map(Atom::text).collect::<Vec<_>>().join(" ")
                )
            }
        }
    }

    fn value(&self) -> f64 {
        match self {
            Self::Atom(atom) => atom.value(),
            Self::Unary { op, arg } => op.apply(arg.value()),
            Self::Fold { op, args } => op.value(&args.iter().map(Atom::value).collect::<Vec<_>>()),
        }
    }
}

/// An expression constant's value: an operation over operands.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct ConstantScenario {
    op: FoldOp,
    #[generator(produce::<Vec<Operand>>().with().len(1usize..=3))]
    args: Vec<Operand>,
}

impl ConstantScenario {
    pub(crate) fn text(&self) -> String {
        format!(
            "{}({})",
            self.op.text(),
            self.args
                .iter()
                .map(Operand::text)
                .collect::<Vec<_>>()
                .join(" ")
        )
    }

    pub(crate) fn value(&self) -> f64 {
        self.op
            .value(&self.args.iter().map(Operand::value).collect::<Vec<_>>())
    }
}
