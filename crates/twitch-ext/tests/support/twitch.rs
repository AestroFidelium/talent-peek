//! A stand-in for Twitch's API on localhost: it gives every request the same answer
//! and hands the requests over to the test.

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use twitch_ext::extension::Extension;
use twitch_ext::pubsub::PubSub;
use twitch_ext::secret::ExtensionSecret;

/// The test extension's secret, as the developer console would show it.
pub(crate) const SECRET: &str = "dGFsZW50LXBlZWstdGVzdC1zZWNyZXQtMzItYnl0ZXM=";
/// The bytes of [`SECRET`].
pub(crate) const KEY: &[u8] = b"talent-peek-test-secret-32-bytes";

/// The answer to every request.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Reply {
    pub(crate) status: u16,
    pub(crate) body: &'static str,
}

impl Reply {
    /// Twitch's answer to a message it took.
    pub(crate) const TAKEN: Self = Self {
        status: 204,
        body: "",
    };
}

/// A request as it came in.
#[derive(Debug)]
pub(crate) struct Request {
    pub(crate) method: String,
    pub(crate) path: String,
    pub(crate) headers: Vec<(String, String)>,
    pub(crate) body: String,
}

impl Request {
    pub(crate) fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(field, _)| field.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    /// The JWT it carries.
    pub(crate) fn token(&self) -> &str {
        self.header("Authorization")
            .and_then(|value| value.strip_prefix("Bearer "))
            .expect("an Authorization: Bearer header")
    }
}

/// A sender for channel 987654321 of the test extension (client id `abc123`, owner
/// 123456789) through the API at `api`.
pub(crate) fn pubsub_at(api: &str) -> PubSub {
    let extension = Extension {
        client_id: "abc123".parse().unwrap(),
        owner: "123456789".parse().unwrap(),
        secret: ExtensionSecret::from_base64(SECRET).unwrap(),
    };
    PubSub::new(api, extension, "987654321".parse().unwrap())
}

pub(crate) struct FakeTwitch {
    origin: String,
    requests: mpsc::Receiver<Request>,
}

impl FakeTwitch {
    /// Listens on a free port of localhost and answers every request with `reply`.
    pub(crate) fn answering(reply: Reply) -> Self {
        let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
        let origin = format!("http://{}", server.server_addr().to_ip().unwrap());
        let (sender, requests) = mpsc::channel();
        // The thread lives as long as the test process: nextest runs each test alone.
        thread::spawn(move || {
            for mut request in server.incoming_requests() {
                let mut body = String::new();
                request.as_reader().read_to_string(&mut body).unwrap();
                let seen = Request {
                    method: request.method().to_string(),
                    path: request.url().to_owned(),
                    headers: request
                        .headers()
                        .iter()
                        .map(|h| (h.field.to_string(), h.value.to_string()))
                        .collect(),
                    body,
                };
                // Handed over before the answer: once the client has its answer, the
                // test has the request.
                if sender.send(seen).is_err() {
                    return;
                }
                let response =
                    tiny_http::Response::from_string(reply.body).with_status_code(reply.status);
                request.respond(response).unwrap();
            }
        });
        Self { origin, requests }
    }

    /// Where it listens, `http://127.0.0.1:<port>`: what goes where Twitch's API is.
    pub(crate) fn origin(&self) -> &str {
        &self.origin
    }

    /// The test sender through this fake.
    pub(crate) fn pubsub(&self) -> PubSub {
        pubsub_at(self.origin())
    }

    /// The request that came in, if one did. A client that has its answer finds its
    /// request here.
    pub(crate) fn request(&self) -> Option<Request> {
        self.requests.try_recv().ok()
    }

    /// The next request, waiting for it at most `seconds`.
    pub(crate) fn next_request(&self, seconds: u64) -> Request {
        self.requests
            .recv_timeout(Duration::from_secs(seconds))
            .expect("a request to the fake Twitch")
    }
}
