//! talent-peek: follows the Heroes of the Storm match on this machine and prints what
//! is known of it, as a JSON line on stdout, whenever that changes. Given a channel,
//! it also sends that to the viewers of the Talent Peek extension on Twitch, signed
//! with the extension secret from the Secret Service. Logs go to stderr (`RUST_LOG`
//! filters them; `info` by default).
//!
//! `TALENT_PEEK_TWITCH_API` replaces Twitch's API address: the tests point it at a
//! fake on localhost.

mod keyring;
mod options;

use std::io::{self, IsTerminal, Write};
use std::thread;
use std::time::{Duration, Instant};

use hots_live::follow::Follower;
use hots_live::watch::GameFolders;
use tracing_subscriber::EnvFilter;
use twitch_ext::extension::Extension;
use twitch_ext::publisher::Publisher;
use twitch_ext::pubsub::{PubSub, TWITCH_API};

use crate::options::{Channel, Command, USAGE};

/// How often the game's folders are looked at: the overlay lags at most this much
/// behind the files.
const POLL: Duration = Duration::from_secs(1);

fn main() -> anyhow::Result<()> {
    let options = match Command::parse(std::env::args_os().skip(1))? {
        Command::Help => {
            writeln!(io::stdout(), "{USAGE}")?;
            return Ok(());
        }
        Command::Follow(options) => options,
    };
    tracing_subscriber::fmt()
        .with_writer(io::stderr)
        .with_ansi(io::stderr().is_terminal())
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let mut twitch = options.twitch.map(publisher).transpose()?;
    let folders = GameFolders::in_prefix(&options.prefix);
    tracing::info!(
        replay = %folders.replay().display(),
        accounts = %folders.accounts().display(),
        "watching the game's folders",
    );
    let mut follower = Follower::new(folders);
    let mut out = io::stdout().lock();
    loop {
        if let Some(snapshot) = follower.poll() {
            let json = serde_json::to_string(snapshot)?;
            writeln!(out, "{json}")?;
            out.flush()?;
            if let Some(twitch) = &mut twitch {
                twitch.update(json);
            }
        }
        if let Some(twitch) = &mut twitch {
            twitch.tick(Instant::now())?;
        }
        thread::sleep(POLL);
    }
}

/// The way to the viewers on `channel`, signed with the secret from the Secret Service.
fn publisher(channel: Channel) -> anyhow::Result<Publisher> {
    let api = std::env::var("TALENT_PEEK_TWITCH_API").unwrap_or_else(|_| TWITCH_API.to_owned());
    let secret = keyring::extension_secret()?;
    tracing::info!(channel = %channel.id, "sending the match to the extension's viewers");
    let extension = Extension {
        client_id: channel.client_id,
        // The streamer owns the extension: one account is both.
        owner: channel.id.clone(),
        secret,
    };
    Ok(Publisher::new(PubSub::new(&api, extension, channel.id)))
}
