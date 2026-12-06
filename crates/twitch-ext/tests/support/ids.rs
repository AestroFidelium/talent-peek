//! Generators of what identifies an extension: each range lives here once.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use bolero::TypeGenerator;
use twitch_ext::extension::Extension;
use twitch_ext::id::{ClientId, UserId};
use twitch_ext::secret::ExtensionSecret;

/// A Twitch user id, as its number.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) struct UserNumber(pub(crate) u64);

impl UserNumber {
    pub(crate) fn text(self) -> String {
        self.0.to_string()
    }

    pub(crate) fn id(self) -> UserId {
        self.text().parse().unwrap()
    }
}

/// One of the 62 letters and digits.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) struct Alphanumeric(#[generator(0u8..62)] u8);

impl Alphanumeric {
    pub(crate) fn char(self) -> char {
        const ALL: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
        char::from(ALL[usize::from(self.0)])
    }
}

/// A client id: the developer console shows 30 letters and digits.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct ClientText(
    #[generator(bolero::produce::<Vec<Alphanumeric>>().with().len(1usize..=30))]
    pub(crate)  Vec<Alphanumeric>,
);

impl ClientText {
    pub(crate) fn text(&self) -> String {
        self.0.iter().map(|c| c.char()).collect()
    }

    pub(crate) fn id(&self) -> ClientId {
        self.text().parse().unwrap()
    }
}

/// The bytes of an extension secret (the developer console's are 32).
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct SecretBytes(
    #[generator(bolero::produce::<Vec<u8>>().with().len(1usize..=64))] pub(crate) Vec<u8>,
);

impl SecretBytes {
    /// As the developer console shows it.
    pub(crate) fn base64(&self) -> String {
        STANDARD.encode(&self.0)
    }

    pub(crate) fn secret(&self) -> ExtensionSecret {
        ExtensionSecret::from_base64(&self.base64()).unwrap()
    }
}

/// What identifies an extension.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct ExtensionParts {
    pub(crate) client: ClientText,
    pub(crate) owner: UserNumber,
    pub(crate) secret: SecretBytes,
}

impl ExtensionParts {
    pub(crate) fn extension(&self) -> Extension {
        Extension {
            client_id: self.client.id(),
            owner: self.owner.id(),
            secret: self.secret.secret(),
        }
    }
}
