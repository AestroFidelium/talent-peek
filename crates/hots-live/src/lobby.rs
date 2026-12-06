//! The players of a match as its lobby file names them.
//!
//! The game writes `replay.server.battlelobby` once, whole, on the loading screen. Near
//! its end every player has a record: a `T:<digits>#<digits>` string, a few bytes of
//! other data, then the BattleTag behind a length byte, as `[clanǂ]Name#1234`. The
//! records come in slot order, so the n-th one is the player with tracker `PlayerID` n
//! (checked on 21 real matches by the corpus tests).

use std::fmt;
use std::str::FromStr;

/// What the game puts between a clan tag and a name.
const CLAN_SEPARATOR: char = '\u{1C2}';
/// How many bytes past its `T:` string a record's BattleTag length byte may sit; real
/// records have about 30.
const TAG_WINDOW: usize = 96;
/// The shortest BattleTag: one letter, `#`, one digit.
const MIN_TAG_LEN: usize = 3;
/// Digits of the number after `#`; more do not fit a `u32` reliably.
const MAX_NUMBER_DIGITS: usize = 8;

/// A Battle.net name and its number, `Name#1234`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BattleTag {
    name: Box<str>,
    number: u32,
}

/// Why a string is not a [`BattleTag`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0:?} is not a BattleTag (Name#1234)")]
pub struct BattleTagError(Box<str>);

impl BattleTag {
    /// The name before `#`.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The number after `#`.
    #[must_use]
    pub fn number(&self) -> u32 {
        self.number
    }
}

/// Text a name or clan tag may be: not empty, no `#`, no clan separator, no control
/// characters.
fn is_plain_text(text: &str) -> bool {
    !text.is_empty()
        && !text
            .chars()
            .any(|c| c == '#' || c == CLAN_SEPARATOR || c.is_control())
}

impl FromStr for BattleTag {
    type Err = BattleTagError;

    /// Parses `Name#1234`. The number has no leading zero, so a tag shows exactly as
    /// it was read.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let error = || BattleTagError(text.into());
        let (name, digits) = text.split_once('#').ok_or_else(error)?;
        let valid_digits = (1..=MAX_NUMBER_DIGITS).contains(&digits.len())
            && digits.bytes().all(|b| b.is_ascii_digit())
            && !digits.starts_with('0');
        if !is_plain_text(name) || !valid_digits {
            return Err(error());
        }
        let number = digits.parse().map_err(|_| error())?;
        Ok(Self {
            name: name.into(),
            number,
        })
    }
}

impl fmt::Display for BattleTag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}#{}", self.name, self.number)
    }
}

/// One player of the lobby.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LobbyPlayer {
    battle_tag: BattleTag,
    clan: Option<Box<str>>,
}

impl LobbyPlayer {
    /// The player's BattleTag.
    #[must_use]
    pub fn battle_tag(&self) -> &BattleTag {
        &self.battle_tag
    }

    /// The player's clan tag, if they are in a clan.
    #[must_use]
    pub fn clan(&self) -> Option<&str> {
        self.clan.as_deref()
    }
}

impl FromStr for LobbyPlayer {
    type Err = BattleTagError;

    /// Parses a record's string, `[clanǂ]Name#1234`.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let (clan, tag) = match text.split_once(CLAN_SEPARATOR) {
            Some((clan, tag)) if is_plain_text(clan) => (Some(clan.into()), tag),
            Some(_) => return Err(BattleTagError(text.into())),
            None => (None, text),
        };
        Ok(Self {
            battle_tag: tag.parse()?,
            clan,
        })
    }
}

/// The players of a lobby, in slot order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lobby {
    players: Box<[LobbyPlayer]>,
}

/// Why a lobby file could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum LobbyError {
    /// The file has no player records.
    #[error("the lobby file has no player records")]
    NoPlayers,
}

impl Lobby {
    /// Reads the players from a lobby file's bytes.
    ///
    /// ```
    /// use hots_live::lobby::Lobby;
    ///
    /// let file = b"..T:1234567890#123\0\x01\x27\x60\x0bPlayer#1234\0..";
    /// let lobby = Lobby::parse(file)?;
    /// assert_eq!(lobby.players()[0].battle_tag().to_string(), "Player#1234");
    /// # Ok::<(), hots_live::lobby::LobbyError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`LobbyError::NoPlayers`] when no record is found.
    pub fn parse(bytes: &[u8]) -> Result<Self, LobbyError> {
        let starts: Vec<usize> = record_starts(bytes).collect();
        let window_ends = starts.iter().skip(1).copied().chain([bytes.len()]);
        let players: Box<[LobbyPlayer]> = starts
            .iter()
            .zip(window_ends)
            .filter_map(|(&start, next)| record_player(bytes, start, next))
            .collect();
        if players.is_empty() {
            return Err(LobbyError::NoPlayers);
        }
        Ok(Self { players })
    }

    /// The players, in slot order.
    #[must_use]
    pub fn players(&self) -> &[LobbyPlayer] {
        &self.players
    }
}

/// Where each record's data starts: just past every `T:<digits>#<digits>\0`.
fn record_starts(bytes: &[u8]) -> impl Iterator<Item = usize> + '_ {
    let digits = |from: usize| {
        bytes.get(from..).map_or(0, |rest| {
            rest.iter().take_while(|b| b.is_ascii_digit()).count()
        })
    };
    bytes
        .windows(2)
        .enumerate()
        .filter(|(_, pair)| *pair == b"T:")
        .filter_map(move |(at, _)| {
            let hash = at + 2 + digits(at + 2);
            let nul = hash + 1 + digits(hash + 1);
            let shaped = hash > at + 2
                && nul > hash + 1
                && bytes.get(hash) == Some(&b'#')
                && bytes.get(nul) == Some(&0);
            shaped.then_some(nul + 1)
        })
}

/// The first length-prefixed, NUL-terminated player string that starts within
/// [`TAG_WINDOW`] bytes of `start`, and before the next record at `next`.
fn record_player(bytes: &[u8], start: usize, next: usize) -> Option<LobbyPlayer> {
    let end = next.min(start.saturating_add(TAG_WINDOW));
    (start..end).find_map(|at| {
        let len = usize::from(*bytes.get(at)?);
        if len < MIN_TAG_LEN {
            return None;
        }
        let text = bytes.get(at + 1..)?.get(..len)?;
        if bytes.get(at + 1 + len) != Some(&0) {
            return None;
        }
        std::str::from_utf8(text).ok()?.parse().ok()
    })
}
