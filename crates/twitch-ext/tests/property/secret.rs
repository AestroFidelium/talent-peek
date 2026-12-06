use std::time::UNIX_EPOCH;

use bolero::check;
use twitch_ext::extension::Extension;
use twitch_ext::jwt::broadcast_token;
use twitch_ext::secret::{ExtensionSecret, SecretError};

use crate::ids_support::{ExtensionParts, SecretBytes};

#[test]
fn whitespace_around_the_secret_is_ignored() {
    check!().with_type::<ExtensionParts>().for_each(|parts| {
        let padded = format!(" \t{}\r\n", parts.secret.base64());
        let extension = Extension {
            secret: ExtensionSecret::from_base64(&padded).unwrap(),
            ..parts.extension()
        };
        let channel = parts.owner.id();
        assert_eq!(
            broadcast_token(&extension, &channel, UNIX_EPOCH),
            broadcast_token(&parts.extension(), &channel, UNIX_EPOCH),
        );
    });
}

#[test]
fn a_secret_does_not_show_in_debug_output() {
    check!().with_type::<SecretBytes>().for_each(|bytes| {
        assert_eq!(format!("{:?}", bytes.secret()), "ExtensionSecret(..)");
    });
}

#[test]
fn an_empty_secret_is_refused() {
    for text in ["", " ", "\n", " \t\r\n"] {
        assert_eq!(
            ExtensionSecret::from_base64(text).unwrap_err(),
            SecretError::Empty,
            "{text:?}"
        );
    }
}

#[test]
fn a_secret_that_is_not_base64_is_refused() {
    // URL-safe base64, a space inside, padding missing, too short, where none goes.
    for text in [
        "c2Vj-mV0",
        "c2Vj cmV0",
        "c2VjcmV0cw",
        "c2VjcmV0cw=",
        "c2VjcmV0===",
        "секрет",
    ] {
        assert_eq!(
            ExtensionSecret::from_base64(text).unwrap_err(),
            SecretError::NotBase64,
            "{text:?}"
        );
    }
}
