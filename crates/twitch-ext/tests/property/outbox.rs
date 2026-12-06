use std::num::NonZeroU32;
use std::time::{Duration, Instant};

use bolero::check;
use twitch_ext::outbox::Outbox;

use crate::outbox_support::{Model, Outcome, Session, Snapshot, Step};

#[test]
fn the_outbox_sends_when_the_model_does() {
    check!().with_type::<Session>().for_each(|session| {
        let start = Instant::now();
        let mut elapsed = Duration::ZERO;
        let mut outbox = Outbox::default();
        let mut model = Model::default();
        for step in &session.steps {
            let now = start + elapsed;
            match *step {
                Step::Update(snapshot) => {
                    outbox.update(snapshot.message());
                    model.update(snapshot);
                }
                Step::Wait(pause) => elapsed += pause.duration(),
                Step::Poll(outcome) => {
                    let expected = model.due(elapsed);
                    let due = outbox.due(now);
                    assert_eq!(
                        due.as_ref().map(|due| due.message().as_str().to_owned()),
                        expected.map(Snapshot::text),
                        "{step:?} at {elapsed:?}"
                    );
                    let Some(due) = due else { continue };
                    match outcome {
                        Outcome::Delivered => due.delivered(now),
                        Outcome::Failed => {
                            let wait = due.failed(now);
                            assert_eq!(wait, Model::backoff(model.failures() + 1));
                        }
                    }
                    model.sent(elapsed, outcome);
                }
            }
        }
    });
}

#[test]
fn requests_are_a_gap_apart_at_least() {
    check!().with_type::<Session>().for_each(|session| {
        let start = Instant::now();
        let mut now = start;
        let mut outbox = Outbox::default();
        let mut last: Option<Instant> = None;
        for step in &session.steps {
            match *step {
                Step::Update(snapshot) => outbox.update(snapshot.message()),
                Step::Wait(pause) => now += pause.duration(),
                Step::Poll(outcome) => {
                    let Some(due) = outbox.due(now) else { continue };
                    if let Some(last) = last {
                        assert!(now - last >= Outbox::GAP, "{:?} apart", now - last);
                    }
                    last = Some(now);
                    match outcome {
                        Outcome::Delivered => due.delivered(now),
                        Outcome::Failed => drop(due.failed(now)),
                    }
                }
            }
        }
    });
}

#[test]
fn the_backoff_doubles_from_two_seconds_up_to_a_minute() {
    check!().with_type::<u32>().for_each(|&failures| {
        let Some(failures) = NonZeroU32::new(failures) else {
            return;
        };
        let expected = 1u64
            .checked_shl(failures.get())
            .map_or(Outbox::MAX_BACKOFF, Duration::from_secs)
            .min(Outbox::MAX_BACKOFF);
        assert_eq!(Outbox::backoff(failures), expected, "{failures}");
    });
}

#[test]
fn nothing_is_due_before_the_first_message() {
    let mut outbox = Outbox::default();
    assert!(outbox.due(Instant::now()).is_none());
}
