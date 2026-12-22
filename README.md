# Talent Peek

A Twitch extension that shows the streamer's current Heroes of the Storm match:
all 10 players with links to their Heroes Profile pages, picked talents, kills and
deaths, and damage / healing numbers that refresh during the match.

The data comes from the game files on the streamer's own computer; the extension
never reads the game's memory.

## How it works

`talent-peek` runs next to the game. Once a second it looks at the files the game
writes while a match runs (the lobby, the growing event stream, the rejoin saves),
follows the match from them, and prints what is known as a JSON line whenever it
changes:

```sh
nix develop
cargo run -p talent-peek -- --prefix ~/Games/umu/umu-default
```

The JSON format is described in `crates/hots-live/src/snapshot.rs`.

### Sending to the extension

Given the channel's Twitch user id and the extension's client id, it also sends each
snapshot to the extension's viewers on that channel (Twitch Extension PubSub: at most
once a second, and again every 10 seconds for viewers who just opened it):

```sh
cargo run -p talent-peek -- --channel <channel id> --client-id <client id>
```

The account that streams must own the extension. Its secret is read from the Secret
Service (KeePassXC with its Secret Service integration on, GNOME Keyring, KWallet):
the entry with the attribute `service=talent-peek`, whose password is the extension
secret as the developer console shows it. `tools/store-secret.sh` asks for the secret
and creates that entry (in KeePassXC, in the group exposed to the Secret Service);
to make it by hand, add `service` = `talent-peek` under *Advanced → Additional
attributes*. The secret never touches the repository, the command line or the
environment.

## Layout

- `crates/hots-live` — the library: decoders for the game's files, the match state
  machine and the folder watcher.
- `crates/twitch-ext` — sending messages to a Twitch extension's viewers: the signed
  JWT, the request, and when the latest message goes out.
- `crates/talent-peek` — the command-line program.
- `crates/hots-data` — the game's data: the heroes' talent trees and the texts of their
  talents and abilities (and of the objectives' vehicles), with the numbers computed as
  the game computes them, written as the JavaScript modules the extension imports.
- `extension/` — the extension's video overlay: invisible hover zones over the game's
  ability bar and quest widgets, the talent panel a hero's portrait opens and the
  scoreboard the score opens. `catalog.js`, `talents.js`, `abilities.js`, `vehicles.js`,
  `img/` and `fonts/` are copied from the game by `tools/extension-assets.py`.
- `docs/` — public pages served by GitHub Pages: the privacy policy and the terms
  of service the Twitch extension listing links to.
- `assets/` — images for the Twitch listing (`src/` holds the SVG sources,
  the PNGs next to it are rendered from them). `src/emblem.svg` is the shared
  emblem that the logo and the discovery image embed; it is not rendered on its own.
  The artwork is original and only imitates the style of the game's talent UI.

## Previewing the overlay

The page uses ES modules, so it needs a web server; this one keeps the browser from
mixing cached scripts with edited ones:

```sh
python3 tools/serve-extension.py
```

Then open `http://localhost:8766/video_overlay.html#demo=match&board=talents&talents=3`:
`demo` picks a sample match (`match`, `try`, `uther`); without it the page waits for the
snapshots the channel broadcasts. `board` opens the scoreboard on a tab (`stats`,
`talents`), `talents` opens a player's talent panel.

## Packaging for Twitch

```sh
python3 tools/package-extension.py
```

It writes `dist/talent-peek-extension.zip`, the page and the files it uses, for the
developer console's *Files → Version Assets*. The viewer path of the video overlay is
`video_overlay.html`.

## Rendering the listing images

```sh
nix shell nixpkgs#resvg nixpkgs#imagemagick -c ./assets/render.sh
```

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT), at your option.

The game's art, fonts and texts copied into `extension/` (`img/`, `fonts/`,
`catalog.js`, `talents.js`, `abilities.js`) belong to Blizzard Entertainment and are
not covered by these licenses.

Talent Peek is a fan-made tool and is not affiliated with or endorsed by
Blizzard Entertainment or Heroes Profile.
