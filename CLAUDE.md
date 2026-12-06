# Talent Peek

A Twitch extension for the owner's own Heroes of the Storm streams: the 10 players of
the running match with their heroes, levels, talents, takedowns / deaths, damage and
healing, and links to their Heroes Profile pages. A full-screen video overlay with hover
zones plus a panel. The data comes from the files the game writes on the streamer's
machine; the game's memory is never read.

## Plan

1. **`hots-live` + `talent-peek` binary** — follow the match from the game's files and
   print a JSON snapshot whenever it changes. Done.
2. **Twitch Extension PubSub sender** — `twitch-ext` + `--channel/--client-id`: the
   snapshots go to the extension's viewers, signed with the extension secret read from
   the Secret Service (KeePassXC). Done.
3. **Frontend** — `panel.html` and `video_overlay.html`; OBS scene detection over
   obs-websocket v5.
4. Screenshots, a local test, submission for Twitch review.

## Layout

- `crates/hots-live` — the library. Pure core, thin shell:
  - `format/` — Blizzard's "versioned" serialization and the MPQ archive. Adapted from
    `hots-replay` (hots-smurf-finder) and **copied**, not shared, so this public repo
    builds on its own (owner's decision).
  - `lobby`, `tracker/` (`tail`: frames out of a growing file; `event`: the events we
    follow), `save/` (`details`: who sits where; `scores`: totals) — the game's files.
  - `game/` — the match state machine (`Idle → Loading → Playing → Ended`), and
    `snapshot` — the published JSON (its module doc is the format reference).
  - `watch/` — polls the folders and turns files into `Input`s; `follow` — watcher →
    game → snapshot, logging what does not fit.
- `crates/twitch-ext` — Twitch's side, pure core, thin shell too: `id`s, `secret`,
  `extension`, `jwt` (HS256, claims written by hand), `message` (≤ 5 KB), `outbox` (when
  the latest message goes out: the pure policy), `pubsub` (one HTTPS request, ureq) and
  `publisher` (outbox + pubsub, the clock passed in).
- `crates/talent-peek` — the binary: polls every second, prints a JSON line on change,
  logs to stderr. `--prefix` is the Wine prefix (default `~/Games/umu/umu-default`).
  `--channel <id> --client-id <id>` also send each snapshot to the extension
  (`keyring` reads the secret, `options` parses the command line).
- `docs/` — privacy policy and terms (GitHub Pages); `assets/` — listing images.

## The game's files (facts verified on the corpus)

Paths inside the Wine prefix, user `steamuser`:
`AppData/Local/Temp/Heroes of the Storm/TempWriteReplayP1/` (the running match) and
`Documents/Heroes of the Storm/Accounts/<id>/<handle>/Saves/Rejoin/` (rejoin saves).

- `replay.server.battlelobby` — written once, whole, on the loading screen. Player
  records come in slot order: record n is tracker `PlayerID` n + 1 (21 matches).
  BattleTags as `[clanǂ]Name#1234` (`ǂ` is U+01C2).
- `replay.tracker.events` — append-only, a 4 KiB page at a time, not compressed.
  `PlayerInit` (id, team, account), `PlayerSpawned` (hero), `TalentChosen`, `LevelUp`,
  `PlayerDeath` (victim, killers). Takedowns and deaths counted from `PlayerDeath` equal
  the scoreboard.
- The scoreboard (event 11) is written as the match ends, with levels filled in. The
  game **also writes it mid-match** with every level 0 (one corpus match, a minute in):
  that one is not the end.
- Rejoin saves (MPQ, `<hash>.StormSave`) — about every 89 s and once right after the
  end. `save.details`: working-set slot + 1 = `PlayerID`, and the account. `save.ioSync22`:
  16 records found by a 16-byte anchor (byte 8 varies by build: C3, C4, C5 seen); stat
  offsets in `save/scores.rs`. Final-save totals equal the replay's scoreboard.
- The final `.StormReplay` is not needed: the live stream's last flush holds the end
  and the final save holds the totals.

## Corpus (local, git-ignored)

Real files hold other players' names and account ids, so they never go into git. The
corpus tests are `#[ignore]`d and read `./corpus` (or `$TALENT_PEEK_CORPUS`):

- `corpus/dragon-shire/` — a live capture (symlink to
  `hots_who_is_it/captures/2026-12-01_dragon-shire`): `files/HH-MM-SS_<name>` (each file
  as it appeared, incl. the rejoin saves and the final tracker stream), `live/HH-MM-SS/`
  (the replay folder every 10 s) and the final `.StormReplay`.
- `corpus/saves/*.StormSave` — rejoin saves; `corpus/replays/*.StormReplay` — replays
  from `Accounts/…/Replays/Multiplayer`. A test pairs each save with the replay whose
  players it seats (at least one pair must exist).

Synthetic inputs for all other tests are built by the writers in `tests/support/`.

**No real player's name, clan or account id goes into the repository** — not in code,
docs, tests or commit messages. Examples use the owner's main account (`Aestro`,
`2-Hero-1-11700908`) or placeholders such as `Player#1234`; tests read real files only
from the corpus, at run time.

## Commands

- `nix develop` (or direnv) — the dev shell; it installs the git hooks.
- `tools/gate quick` (pre-commit), `tools/gate all` (before merging; runs the corpus
  when it exists), `tools/gate cov` (branch coverage, HTML).
- `cargo bench -p hots-live` — divan benches (`benches/tracker.rs`).
- `cargo run -p talent-peek -- --prefix <wine prefix>`; add `--channel <id> --client-id
  <id>` to send to Twitch (the KeePassXC entry must exist, see below;
  `tools/store-secret.sh` asks for the secret and creates it).
- The CLI tests start a private `dbus-daemon` (in the dev shell) with a fake Secret
  Service on it (`tests/support/keyring.rs`) and a fake Twitch API on localhost
  (`twitch-ext/tests/support/twitch.rs`, shared); `TALENT_PEEK_TWITCH_API` points the
  binary at it. A private bus for a manual try must not use the session config's
  service directories: D-Bus activation starts the real KeePassXC on it, which then
  writes into the owner's database.

## Constraints and decisions

- A snapshot must stay within a Twitch extension message (5 KB). Real matches come to
  2.7–3.5 KB; talent names are the bulk. The corpus test checks every match with
  worst-case names.
- The snapshot shows names without the BattleTag number.
- Heroes Profile links: `https://www.heroesprofile.com/Player/<name>/<id>/<region>`,
  from the snapshot's `n` and its account handle `a` (`<region>-Hero-<realm>-<id>`);
  e.g. `Aestro` with `2-Hero-1-11700908` is `/Player/Aestro/11700908/2` (region 2 is
  Europe). The name needs URL-encoding.
- Twitch's "Send Extension PubSub Message" (checked in the docs, 2026-12-07):
  `POST https://api.twitch.tv/helix/extensions/pubsub`, headers `Authorization: Bearer
  <JWT>` and `Client-Id`, body `{"target":["broadcast"],"broadcaster_id":…,
  "is_global_broadcast":false,"message":…}`, 204 on success. The JWT: HS256 under the
  base64-decoded extension secret, claims `exp`, `user_id` (the extension's owner),
  `role` `external`, `channel_id` (a string), `pubsub_perms` `{"send":["broadcast"]}`.
  Limits: the API reference says 100 messages a minute per client id and channel, the
  extensions guide says one a second per channel; the outbox keeps to one a second.
  PubSub does not replay: a viewer who opens the extension gets only later messages.
- The outbox (owner's decision, 2026-12-07): a changed snapshot goes out at most once a
  second; an unchanged one again every 10 s, for viewers who just opened the extension
  (no configuration-service segment); after a failure the next try waits 2 s, 4 s, … up
  to a minute. Busy (429, 5xx), too large (422) and transport errors are retried;
  refusals (other 4xx: wrong ids, secret or clock) stop the program with Twitch's reason.
- The extension secret (owner's decision, 2026-12-07): read at start from the Secret
  Service — KeePassXC with its integration on — over a DH-encrypted session: the one
  unlocked entry with the additional attribute `service=talent-peek`, its password the
  secret as the developer console shows it. Never an env var, a flag or a file. The
  channel id doubles as the extension owner's `user_id`: the streamer owns it.
- HTTPS: ureq 3 with rustls on aws-lc-rs (rustls deprecated its ring provider in
  0.23.48) and webpki roots; JWT on RustCrypto `hmac`/`sha2` (owner's decision).
- Talent names and icons: Blizzard's own game assets are fine for a tool about a
  Blizzard game (owner's decision, 2026-12-06).
- License: MIT OR Apache-2.0.
- Commit and push only when the owner asks.

## Open questions

- What the files look like in observer mode.
- Whether Twitch's 5 KB counts the message or the message as escaped into the request's
  JSON (a 422 in the log would tell); `Message` counts the message.
