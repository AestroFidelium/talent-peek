//! The game's data constants written as expressions, in prefix notation:
//! `<const id="$TyrealLifeRegen" value="/($TyrealLifeMax 480)" evaluateAsExpression="1"/>`.

use std::str::FromStr;

use crate::scan::Cursor;

/// How deep operations may nest: far more than the data needs, little enough that a
/// hostile expression cannot exhaust the stack.
const MAX_DEPTH: usize = 64;

/// A parsed constant expression: a number, another constant (`$Name`) or an operation
/// over operands separated by spaces: `+ - * /`, `negate`, `max`, `min`, `floor`,
/// `round` and `sqrt`.
///
/// ```
/// use hots_data::constant::ConstantExpr;
/// let expr: ConstantExpr = "*(-($Range 1) 0.5)".parse().unwrap();
/// assert_eq!(expr.evaluate(&mut |_| Ok::<_, ()>(5.0)), Ok(2.0));
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct ConstantExpr(Expr);

/// Why a string is not a [`ConstantExpr`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ConstantError {
    /// The text ends inside an operation.
    #[error("the expression ends early")]
    UnexpectedEnd,
    /// A character that cannot come where it stands.
    #[error("unexpected {found:?} at byte {at}")]
    Unexpected {
        /// Its byte offset.
        at: usize,
        /// The character.
        found: char,
    },
    /// An operation the game's constants do not use.
    #[error("unknown operation {0:?}")]
    UnknownOperation(Box<str>),
    /// An operation with the wrong number of operands.
    #[error("{op} cannot take {found} operands")]
    Arity {
        /// The operation.
        op: &'static str,
        /// How many it was given.
        found: usize,
    },
    /// Digits that do not make a number.
    #[error("{0:?} is not a number")]
    Number(Box<str>),
    /// Operations nest deeper than [`MAX_DEPTH`].
    #[error("the expression nests deeper than {MAX_DEPTH} levels")]
    TooDeep,
}

#[derive(Debug, Clone, PartialEq)]
enum Expr {
    Number(f64),
    Constant(Box<str>),
    Call { op: Op, args: Box<[Expr]> },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Max,
    Min,
    Negate,
    Floor,
    Round,
    Sqrt,
}

impl Op {
    fn named(name: &str) -> Option<Self> {
        Some(match name {
            "+" => Self::Add,
            "-" => Self::Sub,
            "*" => Self::Mul,
            "/" => Self::Div,
            "max" => Self::Max,
            "min" => Self::Min,
            "negate" => Self::Negate,
            "floor" => Self::Floor,
            "round" => Self::Round,
            "sqrt" => Self::Sqrt,
            _ => return None,
        })
    }

    fn name(self) -> &'static str {
        match self {
            Self::Add => "+",
            Self::Sub => "-",
            Self::Mul => "*",
            Self::Div => "/",
            Self::Max => "max",
            Self::Min => "min",
            Self::Negate => "negate",
            Self::Floor => "floor",
            Self::Round => "round",
            Self::Sqrt => "sqrt",
        }
    }

    fn takes(self, count: usize) -> bool {
        match self {
            Self::Negate | Self::Floor | Self::Round | Self::Sqrt => count == 1,
            _ => count >= 1,
        }
    }

    /// The operation over `first` and the operands after it; `-` of one operand negates it.
    fn apply(self, first: f64, rest: &[f64]) -> f64 {
        let fold = |f: fn(f64, f64) -> f64| rest.iter().fold(first, |acc, &v| f(acc, v));
        match self {
            Self::Sub if rest.is_empty() => -first,
            Self::Add => fold(|a, b| a + b),
            Self::Sub => fold(|a, b| a - b),
            Self::Mul => fold(|a, b| a * b),
            Self::Div => fold(|a, b| a / b),
            Self::Max => fold(f64::max),
            Self::Min => fold(f64::min),
            Self::Negate => -first,
            Self::Floor => first.floor(),
            // Halves away from zero, as the tooltips round.
            Self::Round => first.round(),
            Self::Sqrt => first.sqrt(),
        }
    }
}

impl ConstantExpr {
    /// The value, each named constant's value given by `resolve`.
    ///
    /// # Errors
    ///
    /// The first error `resolve` returns.
    pub fn evaluate<E>(&self, resolve: &mut impl FnMut(&str) -> Result<f64, E>) -> Result<f64, E> {
        self.0.evaluate(resolve)
    }
}

impl Expr {
    fn evaluate<E>(&self, resolve: &mut impl FnMut(&str) -> Result<f64, E>) -> Result<f64, E> {
        match self {
            Self::Number(value) => Ok(*value),
            Self::Constant(name) => resolve(name),
            Self::Call { op, args } => {
                let values = args
                    .iter()
                    .map(|arg| arg.evaluate(resolve))
                    .collect::<Result<Vec<_>, _>>()?;
                let (first, rest) = values
                    .split_first()
                    .map_or((0.0, &[][..]), |(f, r)| (*f, r));
                Ok(op.apply(first, rest))
            }
        }
    }
}

impl FromStr for ConstantExpr {
    type Err = ConstantError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mut cursor = Cursor::new(text);
        let expr = expr(&mut cursor, 0)?;
        cursor.skip_space();
        match cursor.peek() {
            None => Ok(Self(expr)),
            Some(found) => Err(ConstantError::Unexpected {
                at: cursor.pos(),
                found,
            }),
        }
    }
}

fn expr(cursor: &mut Cursor<'_>, depth: usize) -> Result<Expr, ConstantError> {
    if depth > MAX_DEPTH {
        return Err(ConstantError::TooDeep);
    }
    cursor.skip_space();
    let at = cursor.pos();
    let first = cursor.peek().ok_or(ConstantError::UnexpectedEnd)?;
    let next = cursor.rest().chars().nth(1);
    if first == '$' {
        cursor.bump();
        let name = cursor.take_while(|c| c.is_ascii_alphanumeric() || c == '_');
        if name.is_empty() {
            return Err(cursor.peek().map_or(ConstantError::UnexpectedEnd, |found| {
                ConstantError::Unexpected {
                    at: cursor.pos(),
                    found,
                }
            }));
        }
        return Ok(Expr::Constant(cursor.since(at).into()));
    }
    let number_starts = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit() || c == '.');
    if number_starts(Some(first)) || (first == '-' && number_starts(next)) {
        cursor.bump();
        cursor.take_while(|c| c.is_ascii_digit() || c == '.');
        let digits = cursor.since(at);
        return digits
            .parse()
            .map(Expr::Number)
            .map_err(|_| ConstantError::Number(digits.into()));
    }
    let name = if "+-*/".contains(first) {
        cursor.bump();
        cursor.since(at)
    } else {
        cursor.take_while(|c| c.is_ascii_alphabetic())
    };
    if name.is_empty() {
        return Err(ConstantError::Unexpected { at, found: first });
    }
    let op = Op::named(name).ok_or_else(|| ConstantError::UnknownOperation(name.into()))?;
    if !cursor.eat("(") {
        return Err(cursor.peek().map_or(ConstantError::UnexpectedEnd, |found| {
            ConstantError::Unexpected {
                at: cursor.pos(),
                found,
            }
        }));
    }
    let mut args = Vec::new();
    loop {
        cursor.skip_space();
        if cursor.eat(")") {
            break;
        }
        args.push(expr(cursor, depth + 1)?);
    }
    if !op.takes(args.len()) {
        return Err(ConstantError::Arity {
            op: op.name(),
            found: args.len(),
        });
    }
    Ok(Expr::Call {
        op,
        args: args.into(),
    })
}
