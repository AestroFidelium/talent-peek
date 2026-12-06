use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::keyring_support::{Entry, FakeKeyring};
use crate::token_support::verify;
use crate::twitch_support::{FakeTwitch, KEY, Reply, SECRET};

/// talent-peek sending to channel 987654321 through `twitch`, its secret in `keyring`.
fn talent_peek(keyring: &FakeKeyring, twitch: &FakeTwitch, prefix: &Path) -> Child {
    Command::new(env!("CARGO_BIN_EXE_talent-peek"))
        .arg("--prefix")
        .arg(prefix)
        .args(["--channel", "987654321", "--client-id", "abc123"])
        .env("DBUS_SESSION_BUS_ADDRESS", keyring.address())
        .env("TALENT_PEEK_TWITCH_API", twitch.origin())
        .env("RUST_LOG", "info")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
}

/// Waits for `child` to exit, at most `seconds`, and returns its log.
fn exit_log(child: &mut Child, seconds: u64) -> String {
    let deadline = Instant::now() + Duration::from_secs(seconds);
    while child.try_wait().unwrap().is_none() {
        assert!(Instant::now() < deadline, "still running after {seconds} s");
        thread::sleep(Duration::from_millis(50));
    }
    assert!(!child.wait().unwrap().success());
    let mut log = String::new();
    child
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut log)
        .unwrap();
    log
}

fn stop(mut child: Child) {
    child.kill().unwrap();
    child.wait().unwrap();
}

/// The snapshot a request carries.
fn snapshot(body: &str) -> Value {
    let body: Value = serde_json::from_str(body).unwrap();
    serde_json::from_str(body["message"].as_str().unwrap()).unwrap()
}

#[test]
fn the_match_goes_to_the_channel_signed_with_the_secret_from_the_keyring() {
    let keyring = FakeKeyring::holding(&[Entry::talent_peek(SECRET)]);
    let twitch = FakeTwitch::answering(Reply::TAKEN);
    let prefix = tempfile::tempdir().unwrap();
    let mut child = talent_peek(&keyring, &twitch, prefix.path());

    let first = twitch.next_request(20);
    let mut line = String::new();
    BufReader::new(child.stdout.as_mut().unwrap())
        .read_line(&mut line)
        .unwrap();
    assert_eq!(line, "{\"s\":\"idle\",\"p\":[]}\n", "it still prints");
    assert_eq!(first.header("Client-Id"), Some("abc123"));
    let (_, claims) = verify(first.token(), KEY);
    assert_eq!(claims["channel_id"], "987654321");
    assert_eq!(
        claims["user_id"], "987654321",
        "the channel owns the extension"
    );
    assert_eq!(snapshot(&first.body)["s"], "idle");

    // A match starts loading: the change goes out too.
    let replay = prefix
        .path()
        .join("drive_c/users/steamuser/AppData/Local/Temp/Heroes of the Storm/TempWriteReplayP1");
    fs::create_dir_all(&replay).unwrap();
    fs::write(replay.join("replay.server.battlelobby"), b"").unwrap();
    let second = twitch.next_request(20);
    stop(child);
    assert_eq!(snapshot(&second.body)["s"], "loading");
}

#[test]
fn an_unchanged_match_goes_out_again_for_viewers_who_just_came() {
    let keyring = FakeKeyring::holding(&[Entry::talent_peek(SECRET)]);
    let twitch = FakeTwitch::answering(Reply::TAKEN);
    let prefix = tempfile::tempdir().unwrap();
    let child = talent_peek(&keyring, &twitch, prefix.path());
    let first = twitch.next_request(20);
    let sent = Instant::now();
    let again = twitch.next_request(20);
    stop(child);
    assert_eq!(again.body, first.body);
    assert!(
        sent.elapsed() >= Duration::from_secs(9),
        "{:?}",
        sent.elapsed()
    );
}

#[test]
fn a_busy_twitch_gets_the_message_again_later() {
    let keyring = FakeKeyring::holding(&[Entry::talent_peek(SECRET)]);
    let twitch = FakeTwitch::answering(Reply {
        status: 503,
        body: "",
    });
    let prefix = tempfile::tempdir().unwrap();
    let mut child = talent_peek(&keyring, &twitch, prefix.path());
    twitch.next_request(20);
    let failed = Instant::now();
    twitch.next_request(20);
    assert!(
        failed.elapsed() >= Duration::from_millis(1500),
        "{:?}",
        failed.elapsed()
    );
    assert!(child.try_wait().unwrap().is_none(), "it goes on");
    stop(child);
}

#[test]
fn a_refused_message_stops_it_with_twitchs_reason() {
    let keyring = FakeKeyring::holding(&[Entry::talent_peek(SECRET)]);
    let twitch = FakeTwitch::answering(Reply {
        status: 401,
        body: r#"{"error":"Unauthorized","status":401,"message":"JWT could not be verified"}"#,
    });
    let prefix = tempfile::tempdir().unwrap();
    let mut child = talent_peek(&keyring, &twitch, prefix.path());
    let log = exit_log(&mut child, 20);
    assert!(
        log.contains("Twitch refused the message (401): JWT could not be verified"),
        "{log}"
    );
}

#[test]
fn the_secret_comes_from_one_unlocked_entry() {
    let not_base64 = Entry::talent_peek("not base64!");
    let locked = Entry {
        locked: true,
        ..Entry::talent_peek(SECRET)
    };
    let other = Entry {
        attributes: vec![("service", "something-else")],
        ..Entry::talent_peek(SECRET)
    };
    let unreadable = Entry {
        secret: None,
        ..Entry::talent_peek(SECRET)
    };
    let not_text = Entry {
        secret: Some(b"\xff\xfe"),
        ..Entry::talent_peek(SECRET)
    };
    let cases = [
        (
            vec![],
            "no Secret Service entry has the attribute service=talent-peek",
        ),
        (
            vec![other],
            "no Secret Service entry has the attribute service=talent-peek",
        ),
        (
            vec![locked],
            "the Secret Service entry with service=talent-peek is locked",
        ),
        (
            vec![Entry::talent_peek(SECRET), Entry::talent_peek(SECRET)],
            "2 Secret Service entries have the attribute service=talent-peek",
        ),
        (vec![not_base64], "the extension secret is not base64"),
        (
            vec![unreadable],
            "cannot read the extension secret from the Secret Service",
        ),
        (vec![not_text], "the extension secret is not text"),
    ];
    for (entries, expected) in cases {
        let keyring = FakeKeyring::holding(&entries);
        let twitch = FakeTwitch::answering(Reply::TAKEN);
        let prefix = tempfile::tempdir().unwrap();
        let mut child = talent_peek(&keyring, &twitch, prefix.path());
        let log = exit_log(&mut child, 20);
        assert!(log.contains(expected), "{expected}: {log}");
    }
}

#[test]
fn a_failed_search_is_reported() {
    let keyring = FakeKeyring::refusing_searches();
    let twitch = FakeTwitch::answering(Reply::TAKEN);
    let prefix = tempfile::tempdir().unwrap();
    let mut child = talent_peek(&keyring, &twitch, prefix.path());
    let log = exit_log(&mut child, 20);
    assert!(log.contains("cannot search the Secret Service"), "{log}");
}

#[test]
fn without_a_secret_service_it_says_what_to_start() {
    let prefix = tempfile::tempdir().unwrap();
    // No fake Twitch: it stops before it would send anything to the real one.
    let mut child = Command::new(env!("CARGO_BIN_EXE_talent-peek"))
        .arg("--prefix")
        .arg(prefix.path())
        .args(["--channel", "987654321", "--client-id", "abc123"])
        .env("DBUS_SESSION_BUS_ADDRESS", "unix:path=/nonexistent/bus")
        .env_remove("TALENT_PEEK_TWITCH_API")
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let log = exit_log(&mut child, 20);
    assert!(log.contains("cannot reach the Secret Service"), "{log}");
}
