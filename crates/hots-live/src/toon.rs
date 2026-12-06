//! The permanent account handle, `region-Hero-realm-id`.

use std::fmt;
use std::str::FromStr;

/// The program id every Heroes of the Storm account handle carries.
const PROGRAM: &str = "Hero";

/// A permanent Battle.net account handle such as `2-Hero-1-11700908`: it stays when
/// the player renames. Heroes Profile keys its player pages by name, id and region:
/// `https://www.heroesprofile.com/Player/<name>/<id>/<region>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ToonHandle {
    region: u32,
    realm: u32,
    id: u32,
}

/// Why a string is not a [`ToonHandle`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0:?} is not an account handle (region-Hero-realm-id, e.g. 2-Hero-1-11700908)")]
pub struct ToonHandleError(Box<str>);

impl ToonHandle {
    /// The handle with these parts.
    #[must_use]
    pub fn new(region: u32, realm: u32, id: u32) -> Self {
        Self { region, realm, id }
    }

    /// The Battle.net region: 1 Americas, 2 Europe, 3 Asia, 5 China.
    #[must_use]
    pub fn region(self) -> u32 {
        self.region
    }

    /// The realm within the region.
    #[must_use]
    pub fn realm(self) -> u32 {
        self.realm
    }

    /// The account id within the region.
    #[must_use]
    pub fn id(self) -> u32 {
        self.id
    }
}

/// A decimal number as the game writes one: digits, no leading zero.
fn number(text: &str) -> Option<u32> {
    let canonical = !text.is_empty()
        && text.bytes().all(|b| b.is_ascii_digit())
        && (text == "0" || !text.starts_with('0'));
    canonical.then(|| text.parse().ok()).flatten()
}

impl FromStr for ToonHandle {
    type Err = ToonHandleError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        parse(text).ok_or_else(|| ToonHandleError(text.into()))
    }
}

fn parse(text: &str) -> Option<ToonHandle> {
    let mut parts = text.split('-');
    let [region, program, realm, id] = [(); 4].map(|()| parts.next());
    if program? != PROGRAM || parts.next().is_some() {
        return None;
    }
    Some(ToonHandle::new(
        number(region?)?,
        number(realm?)?,
        number(id?)?,
    ))
}

impl fmt::Display for ToonHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{PROGRAM}-{}-{}", self.region, self.realm, self.id)
    }
}
