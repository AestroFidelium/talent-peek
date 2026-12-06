use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::json;
use twitch_ext::jwt::LIFETIME;
use twitch_ext::message::Message;
use twitch_ext::pubsub::SendError;

use crate::token_support::verify;
use crate::twitch_support::{FakeTwitch, KEY, Reply, pubsub_at};

fn unix_seconds(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH).unwrap().as_secs()
}

#[test]
fn a_message_goes_to_the_channel_with_a_fresh_token() {
    let twitch = FakeTwitch::answering(Reply::TAKEN);
    let message = Message::new(r#"{"s":"idle","p":[]}"#).unwrap();
    let before = unix_seconds(SystemTime::now());
    twitch.pubsub().send(&message).unwrap();
    let after = unix_seconds(SystemTime::now());

    let request = twitch.next_request(10);
    assert_eq!(request.method, "POST");
    assert_eq!(request.path, "/helix/extensions/pubsub");
    assert_eq!(request.header("Client-Id"), Some("abc123"));
    assert_eq!(request.header("Content-Type"), Some("application/json"));
    let (_, claims) = verify(request.token(), KEY);
    assert_eq!(claims["channel_id"], "987654321");
    let expires = claims["exp"].as_u64().unwrap();
    assert!((before + LIFETIME.as_secs()..=after + LIFETIME.as_secs()).contains(&expires));
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&request.body).unwrap(),
        json!({
            "target": ["broadcast"],
            "broadcaster_id": "987654321",
            "is_global_broadcast": false,
            "message": r#"{"s":"idle","p":[]}"#,
        })
    );
}

/// What a send came to, comparable.
#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    Sent,
    Transport,
    Busy(u16, String),
    TooLarge(String),
    Refused(u16, String),
}

fn outcome(result: Result<(), SendError>) -> Outcome {
    match result {
        Ok(()) => Outcome::Sent,
        Err(SendError::Transport(_)) => Outcome::Transport,
        Err(SendError::Busy { status, reason }) => Outcome::Busy(status, reason.into()),
        Err(SendError::TooLarge { reason }) => Outcome::TooLarge(reason.into()),
        Err(SendError::Refused { status, reason }) => Outcome::Refused(status, reason.into()),
    }
}

#[test]
fn twitch_answers_tell_whether_a_later_try_may_go_through() {
    let unauthorized =
        r#"{"error":"Unauthorized","status":401,"message":"JWT could not be verified"}"#;
    let too_large =
        r#"{"error":"Unprocessable Entity","status":422,"message":"message too large"}"#;
    let cases = [
        (200, "", Outcome::Sent),
        (204, "", Outcome::Sent),
        (
            401,
            unauthorized,
            Outcome::Refused(401, "JWT could not be verified".into()),
        ),
        (
            400,
            r#"{"message":"Missing broadcaster_id"}"#,
            Outcome::Refused(400, "Missing broadcaster_id".into()),
        ),
        (403, "forbidden", Outcome::Refused(403, "forbidden".into())),
        (404, "", Outcome::Refused(404, "Not Found".into())),
        (
            422,
            too_large,
            Outcome::TooLarge("message too large".into()),
        ),
        (
            429,
            r#"{"message":"Too Many Requests"}"#,
            Outcome::Busy(429, "Too Many Requests".into()),
        ),
        (500, "  oops\n", Outcome::Busy(500, "oops".into())),
        (503, "", Outcome::Busy(503, "Service Unavailable".into())),
        (302, "", Outcome::Refused(302, "Found".into())),
        (499, "", Outcome::Refused(499, "no reason given".into())),
        (599, "", Outcome::Busy(599, "no reason given".into())),
    ];
    for (status, body, expected) in cases {
        let twitch = FakeTwitch::answering(Reply { status, body });
        let message = Message::new("{}").unwrap();
        assert_eq!(
            outcome(twitch.pubsub().send(&message)),
            expected,
            "{status}"
        );
    }
}

#[test]
fn a_long_answer_is_cut_to_its_start() {
    let body: &'static str = "x".repeat(10_000).leak();
    let twitch = FakeTwitch::answering(Reply { status: 500, body });
    let Outcome::Busy(500, reason) = outcome(twitch.pubsub().send(&Message::new("{}").unwrap()))
    else {
        panic!("a busy Twitch");
    };
    assert!(reason.len() <= 200 + "…".len(), "{} bytes", reason.len());
    assert!(reason.starts_with("xxx"));
}

#[test]
fn an_api_nobody_answers_is_a_transport_error() {
    let address = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap();
    assert_eq!(
        outcome(pubsub_at(&format!("http://{address}")).send(&Message::new("{}").unwrap())),
        Outcome::Transport
    );
}

#[test]
fn an_answer_that_breaks_off_leaves_the_status_name() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = Vec::new();
        let mut buffer = [0; 1024];
        // The request's JSON body is the last thing it sends.
        while !request.ends_with(b"}") {
            let read = stream.read(&mut buffer).unwrap();
            request.extend_from_slice(&buffer[..read]);
        }
        stream
            .write_all(b"HTTP/1.1 500 Internal Server Error\r\nContent-Length: 100\r\n\r\nbroken")
            .unwrap();
        // Closed with 94 of the 100 bytes promised missing.
    });
    let result = pubsub_at(&format!("http://{address}")).send(&Message::new("{}").unwrap());
    server.join().unwrap();
    assert_eq!(
        outcome(result),
        Outcome::Busy(500, "Internal Server Error".into())
    );
}
