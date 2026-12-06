use std::time::{Duration, UNIX_EPOCH};

use bolero::{TypeGenerator, check};
use serde_json::json;
use twitch_ext::extension::Extension;
use twitch_ext::jwt::{LIFETIME, broadcast_token};
use twitch_ext::secret::ExtensionSecret;

use crate::ids_support::{ExtensionParts, UserNumber};
use crate::token_support::verify;

/// A token signed for an extension and a channel at some time.
#[derive(Debug, TypeGenerator)]
struct Signing {
    extension: ExtensionParts,
    channel: UserNumber,
    unix_seconds: u32,
}

#[test]
fn a_broadcast_token_carries_the_claims_twitch_asks_for_signed_with_the_secret() {
    check!().with_type::<Signing>().for_each(|signing| {
        let now = UNIX_EPOCH + Duration::from_secs(signing.unix_seconds.into());
        let token = broadcast_token(&signing.extension.extension(), &signing.channel.id(), now);
        let (header, claims) = verify(token.as_str(), &signing.extension.secret.0);
        assert_eq!(header, json!({"alg": "HS256", "typ": "JWT"}));
        assert_eq!(
            claims,
            json!({
                "exp": u64::from(signing.unix_seconds) + LIFETIME.as_secs(),
                "user_id": signing.extension.owner.text(),
                "role": "external",
                "channel_id": signing.channel.text(),
                "pubsub_perms": {"send": ["broadcast"]},
            })
        );
    });
}

#[test]
fn a_token_matches_one_signed_elsewhere() {
    // Signed with Python's hmac and base64 modules (see the claims in `jwt.rs`).
    let extension = Extension {
        client_id: "abc123".parse().unwrap(),
        owner: "123456789".parse().unwrap(),
        secret: ExtensionSecret::from_base64("dGFsZW50LXBlZWstdGVzdC1zZWNyZXQtMzItYnl0ZXM=")
            .unwrap(),
    };
    let now = UNIX_EPOCH + Duration::from_secs(1_765_000_000);
    let token = broadcast_token(&extension, &"987654321".parse().unwrap(), now);
    assert_eq!(
        token.as_str(),
        "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9\
         .eyJleHAiOjE3NjUwMDAxODAsInVzZXJfaWQiOiIxMjM0NTY3ODkiLCJyb2xlIjoiZXh0ZXJuYWwiLCJjaGFubmVsX2lkIjoiOTg3NjU0MzIxIiwicHVic3ViX3Blcm1zIjp7InNlbmQiOlsiYnJvYWRjYXN0Il19fQ\
         .YhWqSL1r7Jg3uv-Uu5iG-7a0GRMk1E0k5IOgyjILHFU"
    );
}

#[test]
fn a_clock_before_1970_signs_a_token_that_has_expired() {
    let extension = Extension {
        client_id: "abc123".parse().unwrap(),
        owner: "123456789".parse().unwrap(),
        secret: ExtensionSecret::from_base64("c2VjcmV0").unwrap(),
    };
    let token = broadcast_token(
        &extension,
        &"987654321".parse().unwrap(),
        UNIX_EPOCH - Duration::from_secs(10),
    );
    let (_, claims) = verify(token.as_str(), b"secret");
    assert_eq!(claims["exp"], LIFETIME.as_secs());
}

#[test]
fn a_token_does_not_show_in_debug_output() {
    check!().with_type::<Signing>().for_each(|signing| {
        let token = broadcast_token(
            &signing.extension.extension(),
            &signing.channel.id(),
            UNIX_EPOCH,
        );
        assert_eq!(format!("{token:?}"), "Token(..)");
    });
}
