//! The extension secret: the key its JWTs are signed with.

use std::fmt;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

/// An extension's secret, ready to sign with. The developer console shows it
/// base64-encoded. Neither its `Debug` nor its errors show it.
#[derive(Clone)]
pub struct ExtensionSecret {
    /// HMAC-SHA256 keyed with the secret: the key bytes themselves are not kept.
    mac: Hmac<Sha256>,
}

/// Why a string is not an [`ExtensionSecret`]. It never quotes the string.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SecretError {
    /// Nothing is left once the surrounding whitespace is gone.
    #[error("the extension secret is empty")]
    Empty,
    /// The text is not standard base64, as the developer console shows the secret.
    #[error("the extension secret is not base64, as the developer console shows it")]
    NotBase64,
}

impl ExtensionSecret {
    /// The secret as the developer console shows it: standard base64. Whitespace
    /// around it (a newline pasted along) is ignored.
    ///
    /// # Errors
    ///
    /// When nothing is left of `text`, or it is not base64.
    ///
    /// # Panics
    ///
    /// Never: HMAC takes a key of any length, so keying it cannot fail.
    pub fn from_base64(text: &str) -> Result<Self, SecretError> {
        let text = text.trim_ascii();
        if text.is_empty() {
            return Err(SecretError::Empty);
        }
        // The decoding error is dropped: it quotes the offending byte of the secret.
        let key = STANDARD.decode(text).map_err(|_| SecretError::NotBase64)?;
        #[expect(
            clippy::expect_used,
            reason = "HMAC takes a key of any length: `new_from_slice` never fails"
        )]
        let mac = Hmac::new_from_slice(&key).expect("HMAC takes a key of any length");
        Ok(Self { mac })
    }

    /// HMAC-SHA256 of `data` under the secret.
    pub(crate) fn sign(&self, data: &[u8]) -> [u8; 32] {
        self.mac
            .clone()
            .chain_update(data)
            .finalize()
            .into_bytes()
            .into()
    }
}

impl fmt::Debug for ExtensionSecret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ExtensionSecret(..)")
    }
}
