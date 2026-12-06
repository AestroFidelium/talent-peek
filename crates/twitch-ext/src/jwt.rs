//! The JWT an extension backend signs for Twitch's API: HS256 under the extension
//! secret.

use std::fmt;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;

use crate::extension::Extension;
use crate::id::UserId;

/// How long a token stays valid. Each request gets a fresh one, so this only has to
/// cover the request itself and the clock drift between this machine and Twitch.
pub const LIFETIME: Duration = Duration::from_mins(3);

/// A signed JWT. Its `Debug` hides it: until it expires, it lets anyone send to the
/// channel.
#[derive(Clone, PartialEq, Eq)]
pub struct Token(Box<str>);

impl Token {
    /// The token as it goes into an `Authorization: Bearer` header.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Token(..)")
    }
}

/// A token that lets the extension's backend broadcast PubSub messages to the
/// viewers of `channel`, valid for [`LIFETIME`] from `now`.
///
/// It is signed as `role` `external` with the claims Twitch asks for, e.g.
/// `{"exp":1765000180,"user_id":"123456789","role":"external",
/// "channel_id":"123456789","pubsub_perms":{"send":["broadcast"]}}`.
#[must_use]
pub fn broadcast_token(extension: &Extension, channel: &UserId, now: SystemTime) -> Token {
    // A clock before 1970 signs a token that has expired: Twitch refuses it and says so.
    let expires = (now.duration_since(UNIX_EPOCH).unwrap_or_default() + LIFETIME).as_secs();
    // Written by hand rather than serialized: user ids are digits (`UserId` checks),
    // so nothing here needs escaping and nothing can fail.
    let claims = format!(
        r#"{{"exp":{expires},"user_id":"{owner}","role":"external","channel_id":"{channel}","pubsub_perms":{{"send":["broadcast"]}}}}"#,
        owner = extension.owner,
    );
    let mut token = URL_SAFE_NO_PAD.encode(HEADER);
    token.push('.');
    URL_SAFE_NO_PAD.encode_string(claims, &mut token);
    let signature = extension.secret.sign(token.as_bytes());
    token.push('.');
    URL_SAFE_NO_PAD.encode_string(signature, &mut token);
    Token(token.into())
}

/// The JOSE header of an HS256 JWT.
const HEADER: &str = r#"{"alg":"HS256","typ":"JWT"}"#;
