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

## Layout

- `crates/hots-live` — the library: decoders for the game's files, the match state
  machine and the folder watcher.
- `crates/talent-peek` — the command-line program.
- `docs/` — public pages served by GitHub Pages: the privacy policy and the terms
  of service the Twitch extension listing links to.
- `assets/` — images for the Twitch listing (`src/` holds the SVG sources,
  the PNGs next to it are rendered from them). `src/emblem.svg` is the shared
  emblem that the logo and the discovery image embed; it is not rendered on its own.
  The artwork is original and only imitates the style of the game's talent UI.

## Rendering the listing images

```sh
nix shell nixpkgs#resvg nixpkgs#imagemagick -c ./assets/render.sh
```

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT), at your option.

Talent Peek is a fan-made tool and is not affiliated with or endorsed by
Blizzard Entertainment or Heroes Profile.
