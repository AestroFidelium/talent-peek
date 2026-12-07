//! Field paths built from named segments.

use bolero::{Driver, TypeGenerator, ValueGenerator, produce};

/// Characters a name or an index is made of: few, so that names repeat.
const WORD_CHARS: &[char] = &['A', 'b', 'Z', 'x', '0', '9', '_'];

/// A segment's name or an array index, as the game writes them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Word(pub(crate) String);

impl TypeGenerator for Word {
    fn generate<D: Driver>(driver: &mut D) -> Option<Self> {
        (0..(1usize..=8).generate(driver)?)
            .map(|_| {
                WORD_CHARS
                    .get((0..WORD_CHARS.len()).generate(driver)?)
                    .copied()
            })
            .collect::<Option<String>>()
            .map(Word)
    }
}

/// One step of a path: `Name` or `Name[index]`.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct SegmentScenario {
    pub(crate) name: Word,
    pub(crate) index: Option<Word>,
}

/// A path such as `Cost[0].Cooldown.TimeUse`.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct PathScenario {
    #[generator(produce::<Vec<SegmentScenario>>().with().len(1usize..=4))]
    pub(crate) segments: Vec<SegmentScenario>,
}

impl PathScenario {
    /// The path as the game writes it.
    pub(crate) fn text(&self) -> String {
        self.segments
            .iter()
            .map(|segment| match &segment.index {
                Some(index) => format!("{}[{}]", segment.name.0, index.0),
                None => segment.name.0.clone(),
            })
            .collect::<Vec<_>>()
            .join(".")
    }
}
