//! The command line.

use std::ffi::OsString;
use std::path::PathBuf;

use anyhow::{Context, bail};
use twitch_ext::id::{ClientId, UserId};

pub(crate) const USAGE: &str = "\
usage: talent-peek [--prefix <wine prefix>] [--channel <id> --client-id <id>]

Follows the Heroes of the Storm match the game is playing and prints what is known
of it as a JSON line whenever that changes. Given a channel, it also sends that to
the viewers of the Talent Peek extension on it.

  --prefix <path>    the Wine prefix the game runs in [default: ~/Games/umu/umu-default]
  --channel <id>     the Twitch user id of the channel; it owns the extension too
  --client-id <id>   the extension's client id
  -h, --help         print this

The extension secret comes from the Secret Service (KeePassXC): the entry with the
attribute service=talent-peek, whose password is the secret as the developer
console shows it.";

/// What the command line asks for.
#[derive(Debug)]
pub(crate) enum Command {
    /// Print the usage.
    Help,
    /// Follow the match.
    Follow(Options),
}

#[derive(Debug)]
pub(crate) struct Options {
    /// The Wine prefix the game runs in.
    pub(crate) prefix: PathBuf,
    /// Where the snapshots go on Twitch, besides standard output.
    pub(crate) twitch: Option<Channel>,
}

/// A channel the extension's viewers watch.
#[derive(Debug)]
pub(crate) struct Channel {
    /// The channel's user id; the same user owns the extension.
    pub(crate) id: UserId,
    /// The extension's client id.
    pub(crate) client_id: ClientId,
}

impl Command {
    /// What `args` (the arguments after the program's name) ask for.
    pub(crate) fn parse(mut args: impl Iterator<Item = OsString>) -> anyhow::Result<Self> {
        let mut prefix = None;
        let mut channel = None;
        let mut client_id = None;
        while let Some(arg) = args.next() {
            match arg.to_str() {
                Some("--prefix") => prefix = Some(args.next().context("--prefix needs a path")?),
                Some("--channel") => {
                    channel = Some(text(args.next(), "--channel needs a user id")?);
                }
                Some("--client-id") => {
                    client_id = Some(text(args.next(), "--client-id needs a client id")?);
                }
                Some("-h" | "--help") => return Ok(Self::Help),
                _ => bail!("unexpected argument \"{}\"\n\n{USAGE}", arg.display()),
            }
        }
        let twitch = match (channel, client_id) {
            (Some(id), Some(client_id)) => Some(Channel {
                id: id.parse()?,
                client_id: client_id.parse()?,
            }),
            (None, None) => None,
            _ => bail!("--channel and --client-id go together\n\n{USAGE}"),
        };
        let prefix = match prefix {
            Some(prefix) => prefix.into(),
            None => std::env::home_dir()
                .context("no home folder to find the game in; give --prefix")?
                .join("Games/umu/umu-default"),
        };
        Ok(Self::Follow(Options { prefix, twitch }))
    }
}

/// The value after a flag, which must be text.
fn text(value: Option<OsString>, missing: &'static str) -> anyhow::Result<String> {
    value
        .context(missing)?
        .into_string()
        .map_err(|value| anyhow::anyhow!("\"{}\" is not text", value.display()))
}
