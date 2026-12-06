//! What happens around an outbox, step by step, and a model of when it should send.

use std::time::Duration;

use bolero::TypeGenerator;
use twitch_ext::message::Message;

/// One of three snapshots: few enough that the same one comes again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) struct Snapshot(#[generator(0u8..=2)] u8);

impl Snapshot {
    pub(crate) fn text(self) -> String {
        format!(r#"{{"n":{}}}"#, self.0)
    }

    pub(crate) fn message(self) -> Message {
        Message::new(self.text()).unwrap()
    }
}

/// How long nothing happens.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum Pause {
    /// Under the gap and around it.
    Millis(#[generator(0u64..=1500)] u64),
    /// Whole seconds land exactly on the gap, the heartbeat and every backoff.
    Seconds(#[generator(0u64..=70)] u64),
}

impl Pause {
    pub(crate) fn duration(self) -> Duration {
        match self {
            Self::Millis(millis) => Duration::from_millis(millis),
            Self::Seconds(seconds) => Duration::from_secs(seconds),
        }
    }
}

/// How a request goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum Outcome {
    Delivered,
    Failed,
}

#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum Step {
    /// The match changed: a snapshot comes in.
    Update(Snapshot),
    /// Time passes.
    Wait(Pause),
    /// The sender asks whether a message is due and, if one is, sends it.
    Poll(Outcome),
}

#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct Session {
    #[generator(bolero::produce::<Vec<Step>>().with().len(0usize..=80))]
    pub(crate) steps: Vec<Step>,
}

/// A request that went out.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Request {
    pub(crate) at: Duration,
    pub(crate) outcome: Outcome,
}

/// When an outbox should send, written from its documentation.
#[derive(Debug, Default)]
pub(crate) struct Model {
    pub(crate) latest: Option<Snapshot>,
    /// The latest snapshot came after the last request.
    pub(crate) fresh: bool,
    pub(crate) requests: Vec<Request>,
}

impl Model {
    pub(crate) const GAP: Duration = Duration::from_secs(1);
    pub(crate) const HEARTBEAT: Duration = Duration::from_secs(10);

    /// 2 s, 4 s, 8 s, 16 s, 32 s, then a minute.
    pub(crate) fn backoff(failures: u32) -> Duration {
        match failures {
            0 => Duration::ZERO,
            1..=5 => Duration::from_secs(1 << failures),
            _ => Duration::from_secs(60),
        }
    }

    pub(crate) fn update(&mut self, snapshot: Snapshot) {
        if self.latest != Some(snapshot) {
            self.latest = Some(snapshot);
            self.fresh = true;
        }
    }

    /// Failed requests since the last delivered one.
    pub(crate) fn failures(&self) -> u32 {
        let failed = self
            .requests
            .iter()
            .rev()
            .take_while(|request| request.outcome == Outcome::Failed)
            .count();
        u32::try_from(failed).unwrap()
    }

    /// What should go out at `now`.
    pub(crate) fn due(&self, now: Duration) -> Option<Snapshot> {
        let latest = self.latest?;
        let Some(last) = self.requests.last() else {
            return Some(latest);
        };
        let wait = match last.outcome {
            Outcome::Failed => Self::backoff(self.failures()),
            Outcome::Delivered if self.fresh => Self::GAP,
            Outcome::Delivered => Self::HEARTBEAT,
        };
        (now.checked_sub(last.at).unwrap() >= wait).then_some(latest)
    }

    pub(crate) fn sent(&mut self, at: Duration, outcome: Outcome) {
        self.requests.push(Request { at, outcome });
        self.fresh = false;
    }
}
