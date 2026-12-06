//! Generators of player ids and account handles: each range lives here once.

use bolero::{Driver, TypeGenerator, ValueGenerator};
use hots_live::player::PlayerId;

/// A valid player id, 1 to [`PlayerId::MAX`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct AnyPlayer(pub(crate) PlayerId);

impl TypeGenerator for AnyPlayer {
    fn generate<D: Driver>(driver: &mut D) -> Option<Self> {
        PlayerId::new((1..=PlayerId::MAX).generate(driver)?).map(Self)
    }
}

/// The parts of an account handle, `region-Hero-realm-id`.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) struct ToonParts {
    #[generator(0u32..=99)]
    pub(crate) region: u32,
    #[generator(0u32..=9)]
    pub(crate) realm: u32,
    pub(crate) id: u32,
}

impl ToonParts {
    /// The handle as the game writes it.
    pub(crate) fn text(self) -> String {
        format!("{}-Hero-{}-{}", self.region, self.realm, self.id)
    }
}
