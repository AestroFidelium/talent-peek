//! The extension secret, from the Secret Service: KeePassXC on the owner's machine,
//! any other provider (GNOME Keyring, KWallet) works the same.

use std::collections::HashMap;

use anyhow::{Context, bail};
use secret_service::EncryptionType;
use secret_service::blocking::SecretService;
use twitch_ext::secret::ExtensionSecret;

/// The attribute the entry is found by. In KeePassXC: an additional attribute of an
/// entry in a group exposed to the Secret Service.
const ATTRIBUTE: (&str, &str) = ("service", "talent-peek");

/// Reads the extension secret from the one unlocked entry with [`ATTRIBUTE`].
pub(crate) fn extension_secret() -> anyhow::Result<ExtensionSecret> {
    // DH, as libsecret does: the secret does not cross the bus in the clear.
    let service = SecretService::connect(EncryptionType::Dh).context(
        "cannot reach the Secret Service: is KeePassXC running, with its Secret Service \
         integration on?",
    )?;
    let found = service
        .search_items(HashMap::from([ATTRIBUTE]))
        .context("cannot search the Secret Service")?;
    let item = match (found.unlocked.as_slice(), found.locked.is_empty()) {
        ([item], _) => item,
        ([], true) => bail!(
            "no Secret Service entry has the attribute service=talent-peek: in KeePassXC, \
             add it to the entry that holds the extension secret as its password, in a \
             group exposed to the Secret Service"
        ),
        ([], false) => bail!(
            "the Secret Service entry with service=talent-peek is locked: unlock the \
             KeePassXC database"
        ),
        (items, _) => bail!(
            "{} Secret Service entries have the attribute service=talent-peek: keep one",
            items.len()
        ),
    };
    let secret = item
        .get_secret()
        .context("cannot read the extension secret from the Secret Service")?;
    let text = std::str::from_utf8(&secret).context("the extension secret is not text")?;
    Ok(ExtensionSecret::from_base64(text)?)
}
