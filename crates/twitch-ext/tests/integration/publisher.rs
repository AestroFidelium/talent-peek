use std::time::{Duration, Instant};

use serde_json::Value;
use twitch_ext::message::Message;
use twitch_ext::outbox::Outbox;
use twitch_ext::publisher::Publisher;
use twitch_ext::pubsub::SendError;

use crate::twitch_support::{FakeTwitch, Reply, Request};

/// The text a request carries.
fn text(request: &Request) -> String {
    let body: Value = serde_json::from_str(&request.body).unwrap();
    body["message"].as_str().unwrap().to_owned()
}

fn seconds(seconds: u64) -> Duration {
    Duration::from_secs(seconds)
}

#[test]
fn the_latest_text_goes_out_when_the_outbox_says() {
    let twitch = FakeTwitch::answering(Reply::TAKEN);
    let mut publisher = Publisher::new(twitch.pubsub());
    let start = Instant::now();

    publisher.tick(start).unwrap();
    assert!(twitch.request().is_none(), "nothing to send yet");

    publisher.update("first");
    publisher.tick(start).unwrap();
    assert_eq!(text(&twitch.request().unwrap()), "first");

    publisher.update("second");
    publisher.tick(start + Duration::from_millis(500)).unwrap();
    assert!(twitch.request().is_none(), "within the gap");
    publisher.tick(start + Outbox::GAP).unwrap();
    assert_eq!(text(&twitch.request().unwrap()), "second");

    publisher.tick(start + Outbox::GAP + seconds(9)).unwrap();
    assert!(twitch.request().is_none(), "before the heartbeat");
    publisher
        .tick(start + Outbox::GAP + Outbox::HEARTBEAT)
        .unwrap();
    assert_eq!(text(&twitch.request().unwrap()), "second", "the heartbeat");
}

#[test]
fn a_busy_twitch_gets_the_text_again_after_the_backoff() {
    let twitch = FakeTwitch::answering(Reply {
        status: 503,
        body: "",
    });
    let mut publisher = Publisher::new(twitch.pubsub());
    let start = Instant::now();
    publisher.update("text");
    publisher.tick(start).unwrap();
    assert!(twitch.request().is_some());
    publisher.tick(start + seconds(1)).unwrap();
    assert!(twitch.request().is_none(), "within the backoff");
    publisher.tick(start + seconds(2)).unwrap();
    assert_eq!(text(&twitch.request().unwrap()), "text");
}

#[test]
fn a_refused_request_is_an_error() {
    let twitch = FakeTwitch::answering(Reply {
        status: 401,
        body: r#"{"message":"JWT could not be verified"}"#,
    });
    let mut publisher = Publisher::new(twitch.pubsub());
    publisher.update("text");
    let error = publisher.tick(Instant::now()).unwrap_err();
    assert!(
        matches!(&error, SendError::Refused { status: 401, reason } if &**reason == "JWT could not be verified"),
        "{error:?}"
    );
}

#[test]
fn a_text_over_the_limit_leaves_the_one_before() {
    let twitch = FakeTwitch::answering(Reply::TAKEN);
    let mut publisher = Publisher::new(twitch.pubsub());
    let start = Instant::now();
    publisher.update("small");
    publisher.tick(start).unwrap();
    assert_eq!(text(&twitch.request().unwrap()), "small");

    publisher.update("x".repeat(Message::MAX_LEN + 1));
    publisher.tick(start + Outbox::GAP).unwrap();
    assert!(twitch.request().is_none(), "nothing new to send");
    publisher.tick(start + Outbox::HEARTBEAT).unwrap();
    assert_eq!(text(&twitch.request().unwrap()), "small");
}
