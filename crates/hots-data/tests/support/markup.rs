//! Tooltip markup built from named pieces, written as the game writes it.

use bolero::{Driver, TypeGenerator, ValueGenerator, produce};

/// Characters of plain text: no `<`, which opens a tag, but `>` and quotes are fine.
const TEXT_CHARS: &[char] = &['a', 'Z', ' ', '%', '.', '>', '"', '\'', '9', 'é'];

/// A run of plain text.
#[derive(Debug, Clone)]
pub(crate) struct Words(pub(crate) String);

impl TypeGenerator for Words {
    fn generate<D: Driver>(driver: &mut D) -> Option<Self> {
        (0..(1usize..=6).generate(driver)?)
            .map(|_| {
                TEXT_CHARS
                    .get((0..TEXT_CHARS.len()).generate(driver)?)
                    .copied()
            })
            .collect::<Option<String>>()
            .map(Words)
    }
}

#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum ColorName {
    TooltipNumbers,
    TooltipQuest,
    Hex,
}

impl ColorName {
    fn text(self) -> &'static str {
        match self {
            Self::TooltipNumbers => "#TooltipNumbers",
            Self::TooltipQuest => "#TooltipQuest",
            Self::Hex => "ffff8a",
        }
    }
}

/// A value tag: a formula, a constant or a statistic of the match, with or without a
/// precision.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) enum ValueScenario {
    Formula {
        times: u8,
        #[generator(produce::<Option<u8>>().with().value(0u8..=9))]
        precision: Option<u8>,
    },
    Constant {
        #[generator(produce::<Option<u8>>().with().value(0u8..=9))]
        precision: Option<u8>,
    },
    Statistic {
        #[generator(produce::<Option<u8>>().with().value(0u8..=9))]
        precision: Option<u8>,
    },
}

impl ValueScenario {
    /// The tag's formula, constant or statistic, as written.
    pub(crate) fn source(&self) -> String {
        match self {
            Self::Formula { times, .. } => format!("Effect,Bolt,Amount*{times}"),
            Self::Constant { .. } => "$BoltCount".to_owned(),
            Self::Statistic { .. } => "GenericHeroRealScoreValue1".to_owned(),
        }
    }

    fn text(&self) -> String {
        let (attribute, precision) = match self {
            Self::Formula { precision, .. } => ("ref", precision),
            Self::Constant { precision } => ("const", precision),
            Self::Statistic { precision } => ("score", precision),
        };
        let precision = precision
            .map(|p| format!(" precision=\"{p}\""))
            .unwrap_or_default();
        format!("<d {attribute}=\"{}\"{precision}/>", self.source())
    }
}

/// A piece inside a coloured or styled run.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) enum InnerPiece {
    Text(Words),
    Newline,
    Value(ValueScenario),
}

impl InnerPiece {
    fn text(&self) -> String {
        match self {
            Self::Text(words) => words.0.clone(),
            Self::Newline => "<n/>".to_owned(),
            Self::Value(value) => value.text(),
        }
    }
}

#[derive(Debug, Clone, TypeGenerator)]
pub(crate) enum PieceScenario {
    Inner(InnerPiece),
    QuestIcon,
    Colored {
        color: ColorName,
        #[generator(produce::<Vec<InnerPiece>>().with().len(0usize..=3))]
        content: Vec<InnerPiece>,
    },
    Styled {
        #[generator(produce::<Vec<InnerPiece>>().with().len(0usize..=3))]
        content: Vec<InnerPiece>,
    },
}

/// A tooltip.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct MarkupScenario {
    #[generator(produce::<Vec<PieceScenario>>().with().len(0usize..=8))]
    pub(crate) pieces: Vec<PieceScenario>,
}

impl MarkupScenario {
    /// The markup in the form `Markup`'s `Display` writes.
    pub(crate) fn text(&self) -> String {
        self.pieces
            .iter()
            .map(|piece| match piece {
                PieceScenario::Inner(inner) => inner.text(),
                PieceScenario::QuestIcon => {
                    "<img path=\"@UI/StormTalentInTextQuestIcon\"/>".to_owned()
                }
                PieceScenario::Colored { color, content } => {
                    format!("<c val=\"{}\">{}</c>", color.text(), inner_text(content))
                }
                PieceScenario::Styled { content } => {
                    format!(
                        "<s val=\"StandardTooltipHeader\">{}</s>",
                        inner_text(content)
                    )
                }
            })
            .collect()
    }

    /// The sources of the value tags, in reading order.
    pub(crate) fn values(&self) -> Vec<String> {
        let inner = |piece: &InnerPiece| match piece {
            InnerPiece::Value(value) => Some(value.source()),
            _ => None,
        };
        self.pieces
            .iter()
            .flat_map(|piece| match piece {
                PieceScenario::Inner(piece) => inner(piece).into_iter().collect(),
                PieceScenario::QuestIcon => Vec::new(),
                PieceScenario::Colored { content, .. } | PieceScenario::Styled { content } => {
                    content.iter().filter_map(inner).collect()
                }
            })
            .collect()
    }
}

fn inner_text(content: &[InnerPiece]) -> String {
    content.iter().map(InnerPiece::text).collect()
}
