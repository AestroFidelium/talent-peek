//! talent-peek: follows the Heroes of the Storm match on this machine and prints what
//! is known of it, as a JSON line on stdout, whenever that changes. Logs go to stderr
//! (`RUST_LOG` filters them; `info` by default).

use std::ffi::OsString;
use std::io::{self, IsTerminal, Write};
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

use anyhow::{Context, bail};
use hots_live::follow::Follower;
use hots_live::watch::GameFolders;
use tracing_subscriber::EnvFilter;

const USAGE: &str = "\
usage: talent-peek [--prefix <wine prefix>]

Follows the Heroes of the Storm match the game is playing and prints what is known
of it as a JSON line whenever that changes.

  --prefix <path>  the Wine prefix the game runs in [default: ~/Games/umu/umu-default]
  -h, --help       print this";

/// How often the game's folders are looked at: the overlay lags at most this much
/// behind the files.
const POLL: Duration = Duration::from_secs(1);

fn main() -> anyhow::Result<()> {
    let Some(prefix) = prefix(std::env::args_os().skip(1))? else {
        writeln!(io::stdout(), "{USAGE}")?;
        return Ok(());
    };
    tracing_subscriber::fmt()
        .with_writer(io::stderr)
        .with_ansi(io::stderr().is_terminal())
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let folders = GameFolders::in_prefix(&prefix);
    tracing::info!(
        replay = %folders.replay().display(),
        accounts = %folders.accounts().display(),
        "watching the game's folders",
    );
    let mut follower = Follower::new(folders);
    let mut out = io::stdout().lock();
    loop {
        if let Some(snapshot) = follower.poll() {
            serde_json::to_writer(&mut out, snapshot)?;
            out.write_all(b"\n")?;
            out.flush()?;
        }
        thread::sleep(POLL);
    }
}

/// The Wine prefix the arguments name, or the default one; `None` when they ask for
/// help.
fn prefix(mut args: impl Iterator<Item = OsString>) -> anyhow::Result<Option<PathBuf>> {
    let mut prefix = None;
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--prefix") => prefix = Some(args.next().context("--prefix needs a path")?),
            Some("-h" | "--help") => return Ok(None),
            _ => bail!("unexpected argument \"{}\"\n\n{USAGE}", arg.display()),
        }
    }
    if let Some(prefix) = prefix {
        return Ok(Some(prefix.into()));
    }
    let home = std::env::home_dir().context("no home folder to find the game in; give --prefix")?;
    Ok(Some(home.join("Games/umu/umu-default")))
}
