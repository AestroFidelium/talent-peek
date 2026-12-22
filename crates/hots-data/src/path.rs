//! A field's path inside an entry: `MultiplicativeModifierArray[GrowingNightmarePassive].Modifier`.

use std::fmt;
use std::str::FromStr;

/// The path of a field inside a catalog entry: segments separated by dots, each a name
/// with an optional array index (a number or an index's name).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FieldPath(Box<[Segment]>);

/// One step of a [`FieldPath`]: `Name` or `Name[index]`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Segment {
    name: Box<str>,
    index: Option<Box<str>>,
}

/// Why a string is not a [`FieldPath`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{path:?} is not a field path: {problem}")]
pub struct PathError {
    path: Box<str>,
    problem: &'static str,
}

impl FieldPath {
    /// The path of one field without an index. `name` must be a valid name, as the
    /// crate's own literals are.
    pub(crate) fn named(name: &str) -> Self {
        Self::of(&[(name, None)])
    }

    /// The path of these names and indices (`Cost.Vital[Energy]` is
    /// `[("Cost", None), ("Vital", Some("Energy"))]`), valid as the crate's own literals are.
    pub(crate) fn of(segments: &[(&str, Option<&str>)]) -> Self {
        Self(
            segments
                .iter()
                .map(|&(name, index)| Segment {
                    name: name.into(),
                    index: index.map(Box::from),
                })
                .collect(),
        )
    }

    /// The path with an array's first element named by the array alone, as the data may
    /// write it either way: `Amount[0]` is `Amount`.
    pub(crate) fn without_zeros(&self) -> Self {
        Self(
            self.0
                .iter()
                .map(|segment| Segment {
                    name: segment.name.clone(),
                    index: segment.index.clone().filter(|index| &**index != "0"),
                })
                .collect(),
        )
    }

    /// The segments, outermost first.
    #[must_use]
    pub fn segments(&self) -> &[Segment] {
        &self.0
    }
}

impl Segment {
    /// The field's name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The array index, if the segment has one.
    #[must_use]
    pub fn index(&self) -> Option<&str> {
        self.index.as_deref()
    }
}

/// Letters, digits and `_`: what the game's names and indices are made of.
fn is_word(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

impl FromStr for FieldPath {
    type Err = PathError;

    fn from_str(path: &str) -> Result<Self, Self::Err> {
        let error = |problem| PathError {
            path: path.into(),
            problem,
        };
        path.split('.')
            .map(|segment| {
                let (name, index) = match segment.split_once('[') {
                    Some((name, rest)) => {
                        let index = rest
                            .strip_suffix(']')
                            .ok_or_else(|| error("an index without `]`"))?;
                        if !is_word(index) {
                            return Err(error("an index is a name or a number"));
                        }
                        (name, Some(index.into()))
                    }
                    None => (segment, None),
                };
                if !is_word(name) {
                    return Err(error("a segment's name is letters, digits and `_`"));
                }
                Ok(Segment {
                    name: name.into(),
                    index,
                })
            })
            .collect::<Result<_, _>>()
            .map(Self)
    }
}

impl fmt::Display for FieldPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, segment) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_str(".")?;
            }
            f.write_str(&segment.name)?;
            if let Some(index) = &segment.index {
                write!(f, "[{index}]")?;
            }
        }
        Ok(())
    }
}
