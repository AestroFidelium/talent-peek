use std::time::UNIX_EPOCH;

use bolero::check;
use twitch_ext::extension::Extension;
use twitch_ext::jwt::broadcast_token;
use twitch_ext::secret::ExtensionSecret;

#[test]
fn secret_reading_is_total_and_what_it_reads_signs() {
    check!().for_each(|bytes: &[u8]| {
        let Ok(text) = std::str::from_utf8(bytes) else {
            return;
        };
        if let Ok(secret) = ExtensionSecret::from_base64(text) {
            let extension = Extension {
                client_id: "abc123".parse().unwrap(),
                owner: "123456789".parse().unwrap(),
                secret,
            };
            let token = broadcast_token(&extension, &"987654321".parse().unwrap(), UNIX_EPOCH);
            assert_eq!(token.as_str().split('.').count(), 3);
        }
    });
}
