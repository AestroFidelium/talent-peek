//! What identifies an extension to Twitch and signs for it.

use crate::id::{ClientId, UserId};
use crate::secret::ExtensionSecret;

/// An extension, as its backend speaks for it.
#[derive(Debug, Clone)]
pub struct Extension {
    /// Its client id.
    pub client_id: ClientId,
    /// The Twitch user who owns it.
    pub owner: UserId,
    /// Its secret, which signs the requests.
    pub secret: ExtensionSecret,
}
