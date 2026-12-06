//! Twitch's ids: an extension's client id and a user's id.

use std::fmt;
use std::str::FromStr;

/// An extension's client id, as the developer console shows it: letters and digits.
/// It is public: Twitch hands it to every viewer's browser.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ClientId(Box<str>);

/// Why a string is not a [`ClientId`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0:?} is not a client id (letters and digits, as the developer console shows it)")]
pub struct ClientIdError(Box<str>);

impl ClientId {
    /// The id as Twitch writes it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for ClientId {
    type Err = ClientIdError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        // Letters and digits only: the id goes into a request header as it is.
        if text.is_empty() || !text.bytes().all(|b| b.is_ascii_alphanumeric()) {
            return Err(ClientIdError(text.into()));
        }
        Ok(Self(text.into()))
    }
}

impl fmt::Display for ClientId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A Twitch user id, such as a channel's: decimal digits, `123456789`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UserId(Box<str>);

/// Why a string is not a [`UserId`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0:?} is not a Twitch user id (decimal digits, e.g. 123456789)")]
pub struct UserIdError(Box<str>);

impl UserId {
    /// The id as Twitch writes it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for UserId {
    type Err = UserIdError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        // Digits only: the id goes into the JWT's JSON as it is, needing no escaping.
        if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
            return Err(UserIdError(text.into()));
        }
        Ok(Self(text.into()))
    }
}

impl fmt::Display for UserId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
