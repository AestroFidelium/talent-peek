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
    follow; `unit`: the heroes' and vehicles' units among them), `save/` (`details`: who
    sits where; `scores`: totals; `counters`: how far the quests are) — the game's files.
  - `game/` — the match state machine (`Idle → Loading → Playing → Ended`) with `units`
    (whose blow killed whom, who drives what), and `snapshot` — the published JSON (its
    module doc is the format reference).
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
- `crates/hots-data` — the game's data (not the match): the texts of the heroes' talents
  and abilities with their numbers computed as the game computes them, for the tooltips.
  `node`, `catalog`, `path` and `data` read the XML catalogs (`GameData`: parents, class
  defaults, constants); `formula` (`<d ref>`) and `constant` (prefix expressions);
  `markup` (the strings' tags), `strings`, `palette` (FontStyles colours); `hero` (talent
  tree, hero-select abilities, level scaling), `layout` (the command card's keys),
  `tooltip` (markup → coloured runs, growing numbers), `button` (a button's strings and
  icon), `face` (its texts drawn), `talent` with `hotkey` (its row's frame), `quest`,
  `counting` (what completes a quest and which counter is its), `listed` (a hero-select
  ability), `ability` with `cost` and `cooldown` (its tooltip's lines) and `appended` (the
  talents it tells of), `vehicle` (an objective's, off its map's mod) with `upgrade` (what
  its upgrades add); `game` loads the extracted mods; `export` and the binary `hero-texts`
  write the JS modules.
- `extension/` — the extension's pages. `video_overlay.html` (`overlay.js` is its main,
  `overlay.css` + `scoreboard.css`) lies over the stream's 16:9 video, in the game's
  layout units scaled by height / 1200:
  - `hud.js` — invisible zones over the game's own HUD: the ability buttons (Q W E R D,
    the mount Z), the active talents over them, the hero's own widget right of the portrait
    and the buffs under the health bar show tooltips; the portrait and the heroes' portraits
    in the top bar open the talent panel, the score the scoreboard.
  - `kit.js` — what those zones tell of, for a player: the abilities on each key (in a
    vehicle the vehicle's), the active talents, the widget's and the buffs' subjects.
    `status.js` is the widgets' table, hero → ids, written by hand from their layouts.
  - `progress.js` — how far a player's quests are: the snapshot's counters (`q`) read by
    each quest's `counting`. The binary knows none of the game's data, the page has it.
  - `command-card.js` — another hero's ability buttons, drawn over the stream's while their
    talents are open; `hero-widgets.js` — that hero's widget, on the talent panel's base.
    `anchor.js` writes what an element tells of as the data attributes `tips.js` reads.
  - `talent-panel.js` — the game's talent panel (`HeroTalentTreeSelectionPanel`), drawn
    and clickable: a player's whole tree, a tier's rows over the tier buttons, picks
    marked. The streamer's portrait opens theirs, a scoreboard portrait anyone's. A row is
    `picked`, `available`, `unavailable` (another is picked, or its requirement is not
    met) or `preview` (the tier is not open yet: as an open one, its icon dimmed).
  - `scoreboard.js` — the game's leader panel (the Tab screen) rebuilt from
    `HeroLeaderPanel.StormLayout`, with the baseline quest column.
  - `tooltip.js` places the game's tooltip, `tips.js` fills it (a talent's
    `HeroTalentTooltip`, an ability's name, hotkey, cost, cooldown, text and what the
    picked talents add, a quest's, the game's lines from `catalog.js` `tips`), `runs.js`
    draws a text at a level; `hotkey.js` the hotkey frame; `filters.js` the SVG colour
    filters; `live.js` takes the snapshots the channel broadcasts (Twitch's helper),
    `demo.js` holds sample ones.
  - `catalog.js`, `talents.js` (texts and `TREES`), `abilities.js` (abilities and
    `QUESTS`), `vehicles.js`, `img/` and `fonts/` come from the game, written by
    `tools/extension-assets.py` (not by hand), for every hero. An ability's icon that is a
    talent's too lies in `img/talents` alone; `catalog.js` holds the paths.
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
- A solo kill is the killing blow; the other killers of a `PlayerDeath` assist, so solo
  kills + assists = takedowns on every board. The stream names the blow in the hero unit's
  `UnitDied` (event 2, its killer's unit), at most a loop before the `PlayerDeath`. Kills by
  a minion or a tower, and those of Leoric (his unit does not die) and Tyrael (it dies 63
  loops later) are not found there: at least 90 % are, and the next rejoin save has them
  all, for itself and the deaths before it.
- Who steers a vehicle: its unit (`VehicleDragon`, `VolskayaVehicle`, its gunner's seat
  `VolskayaVehicleGunner`) changes owner (event 3) to the player, and back or dies. Its
  power is the upgrades (event 5) its owner has had by then. No other map's vehicle is
  known.
- The scoreboard (event 11) is written as the match ends, with levels filled in. The
  game **also writes it mid-match** with every level 0 (one corpus match, a minute in):
  that one is not the end.
- Rejoin saves (MPQ, `<hash>.StormSave`) — about every 89 s and once right after the
  end. `save.details`: working-set slot + 1 = `PlayerID`, and the account. `save.ioSync22`:
  16 records found by a 16-byte anchor (byte 8 varies by build: C3, C4, C5 seen); stat
  offsets in `save/scores.rs` (damage, healing, self healing, experience, solo kills,
  takedowns, deaths). Final-save totals equal the replay's scoreboard.
- `save.ioSync34` begins with every behavior on the units (used slots and capacity, `u32`
  each, then the slots; a free one is 8 bytes, a behavior 71 and its class's own, a token
  counter 90; the module doc of `save/counters.rs` has the fields). A quest is a token
  counter: its owner, its type (the behavior's index in what the game loaded, new with
  every build), the loop it was added in (the one after `TalentChosen` or `PlayerSpawned`)
  and its count, 20.12 fixed. A quest that counts globes equals the globes the tracker
  stream shows since the pick (checked on 32 saves).
- The final `.StormReplay` is not needed: the live stream's last flush holds the end
  and the final save holds the totals.

## The game's data (facts verified on all 1931 talents and 567 abilities, 2026-12 extraction)

- Loading: `core.stormmod`, `heroesdata.stormmod`, then `heromods/*` sorted; in each, the
  top-level `GameData/*.xml`, then the files its `GameData.xml` lists. The lists ignore
  case (239 paths differ from the files'), and 2 listed files do not exist.
- A field: the entry's definitions, latest first, then its `parent` chain, then the
  class default (an entry with `default="1"` and no id); unset is 0. Values may be `$X`
  or `-$X` constants; `evaluateAsExpression` constants are prefix expressions (`+ - * /`,
  `negate`, `max`, `min`, `floor`, `round`, `sqrt`).
- Talent → `Face` button → its inherited `Name`/`Tooltip` string keys (the default button
  writes `Button/Name/##id##`) → `GameStrings.txt`.
- Formulas (`<d ref="…"/>`): a running total from 0, each term applied with the operator
  before it, strictly left to right (`1+X*100` is `(1+X)*100`). No negation: of operators
  in a row the last counts (Anduin's `(1-X)*-1`, X = -60, is 61 - 1 = 60, checked in the
  game by the owner); a term with none takes the one before (Gazlowe's `100(100*X)`
  adds). A `)` that closes nothing, a `,` after a reference and a `.` before its field
  are read past. A nested
  `[d ref='…'/]` rounds at its own precision first; the default precision is 0 and halves
  round away from zero (Gall: 3.875 s × 5 = "20 bolts").
- Blizzard ships slips in formulas now and then and fixes them some patches later. With
  the rules above all 1931 talents of the 2026-12 extraction read, and every ability but
  Kerrigan's Ravage (`Effect,X,Value,<accumulator>,Scale`); what cannot be read shows as
  `?`, and the corpus tests allow a handful of those and no other failure.
- A statistic of the running match (`<d score="…"/>`, `$BehaviorStackCount:…$` in a
  formula: Genji's damage deflected, Kel'Thuzad's stacks) is not in the data: `?`.
- Abilities: those the hero's latest definition listing `HeroAbilArray` flags
  `ShowInHeroSelect`, in its order. The key: the slot (`Ability1`–`3` Q W E, `Heroic` R,
  `Trait` D, `Mount` Z) of the hero unit's (`Unit`, default `Hero##id##`) `CardLayouts`
  button with the same `Face`, else with the ability's `AbilCmd`, else from the flags
  (`Heroic`, `Trait`, `MountReplacement`); 12 of 567 sit on no key (picking a Viking,
  Hogger's Rage).
- An ability's cost: the first vital (Energy, Life, Shields) whose button
  `TooltipVitalName[v]` names a string (`Mana: %1`; empty hides it) and that the ability
  spends (`Cost.Vital[v]` > 0) or the button's `TooltipVitalOverrideText[v]` writes. Its
  cooldown: none with `TooltipFlags[ShowCooldown]` 0; `Cooldown: ` and the button's
  `TooltipCooldownOverrideText`; else `Cost.Charge.TimeUse` (`Charge Cooldown:` with more
  than one charge); else `Cost.Cooldown.TimeUse`. An override names a string or is the
  text itself (Tychus's `10 Seconds`). The charge rule follows HeroesDataParser and is not
  yet checked in the game (Tracer's Blink reads 9 s, Genji's Shuriken 12 s).
- Level scaling: the hero's `LevelScalingArray`, by fields (`Amount[0]` is `Amount`). The
  data holds the numbers of level 0: a hero of level n reads value × (1 + growth)^n, the
  growth in fixed point (4 % is 164/4096). Checked on the owner's screenshots of Uther
  (2026-12-22): Holy Light 362 → 376 at level 1, Holy Radiance 194 → 202 → 210, his
  Health 1975 → 2222 at level 3 and 2500 at 6 (exactly 4 % would give 2499). The modules
  hold value and growth, the page computes the number at the player's level. A formula
  grows as a whole: it is evaluated again with the fields grown, so a ratio of two
  growing fields does not (908 grow in proportion, 48 not at all; Probius's Shield
  Capacitor, neither, is shown constant). What talents change in a number is not applied.
- What an ability's tooltip adds for picked talents: its command card button's
  `TooltipAppender`s, `Validator` (`CValidatorPlayerTalent`, combined by
  `CValidatorCombine`) → `Face`, a talent's button. In short (`SimpleDisplayText`) with the
  hint `Hold (Alt) for more information`, whole while Alt is held (here: on a click, see
  the decisions). A text that also needs
  a state of the match counts as the talent's.
- A passive ability (its card button is of type `Passive`) shows no key in its tooltip.
- A line break is written `<n/>`, `<n>` or `</n>`: all three break the line.
- A vehicle's abilities: its unit's (`CUnit`) last command card button on each key that is
  passive or whose ability exists (Volskaya's `FighterFlight` does not). They are in the
  maps' own mods (`dragonshire`, `volskayadata`). Its numbers grow by its upgrades, not by
  level: `CUpgrade` `EffectArray` adds to a field per upgrade (Flame Breath 85 + 12 each).
- The talent tree: the hero's latest `TalentTreeArray` grouped by `Tier`, each tier's
  talents by `Column`; `PrerequisiteTalentArray` is what a talent requires. A tier's
  level and whether it holds the heroics: `TalentTierArray[tier - 1]` `Level` /
  `ContainsHeroic`, an array heroes override by index (Chromie 1 2 5 8 11 14 18, the
  rest 1 4 7 10 13 16 20; the heroics at 10, Varian's at 4).
- A talent row's short text: its button's `SimpleDisplayText` string (all 1931 have one).
- A talent row's hotkey frame, our rules fitted on Orphea's first tier and Uther's rows
  (14 talents on the owner's screenshots): the label is the key of the hero-select
  ability the talent's `Abil` is (D reads `Trait`, an `Active` one on R `Heroic (R)`),
  else `Trait` when `Trait` is set, else `Active` when `Active` is set, else `Passive`.
  The key goes first: Uther's Armor of Faith is flagged `Trait` and names Holy Light,
  the game says `Q`. The mark: a quest with `QuestData` `StackBehavior`, else the
  upgrade arrow when the talent is not `Active` and is a trait or sits on a key, else
  none. An `Active` talent whose `Abil` is a hero-select ability is that ability (the
  heroics): its row links to it, and the R zone shows the picked one.
- A hero's quest from the start (the scoreboard's quest column, `BaseQuestIcon0`/`1`): a
  behavior its units (`Unit`, `AlternateUnitArray`) link in `BehaviorArray` with
  `BehaviorCategories[Quest]` 1 (inherited from the quest tokens; Leoric's swing counter
  sets it back to 0). Its `Face` button has the name and icon: Zul'jin's is `You Want
  Axe?`, not Berserker (owner, 2026-12-22). 23 heroes have one each, the rewards by level
  (Stitches's Hook at 13, Maiev's Vault at 20) among them; heroics' quests are none. The
  text shown is the button's `SimpleDisplayText`: its tooltip counts the running match.

- How a quest counts: its counter is the talent's `QuestData` `StackBehavior`, or the
  starting quest's behavior. Its goal, in this order: a `ConditionalEvents` with the event
  `QuestComplete` (the count goes on after it: Chen's Accumulating Flame at 80, though its
  `TargetCount` says 400); one without `Compare` whose events have no `EventId` (Auriel's 25:
  the count then jumps to the `Max`); the `Max` under 1000, or a greater one that the text
  names (Jaina's 30000); `TargetCount` only when the counter is the hero's own (Nazeebo's
  Vile Infection, 175). No `Max` is the engine's own, 5. Else it has no end (Whitemane's). An
  `Init` at the `Max` is a gambit: it starts there and falls.
- Which of the counters that came along is the quest's: the behaviors are numbered by the
  first place in the files that defines one or refers to it (`Reference="Behavior,X,…"`), so
  the distance from the first counter that came with the same talent tells it, and where
  files not read here refer to some (Varian's High King's Quest), its rank. 167 of 173 on the
  corpus by distance, the rest by rank.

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
- `corpus/game` — symlink to the game extracted from CASC (`/mnt/Projects/HotsExtracted`):
  `hots-data`'s corpus tests read every hero's talents and check numbers the game shows.

Synthetic inputs for all other tests are built by the writers in `tests/support/`.

**No real player's name, clan or account id goes into the repository** — not in code,
docs, tests or commit messages. Examples use the owner's main account (`Aestro`,
`2-Hero-1-11700908`) or placeholders such as `Player#1234`; tests read real files only
from the corpus, at run time.

## Commands

- `nix develop` (or direnv) — the dev shell; it installs the git hooks.
- `tools/gate quick` (pre-commit), `tools/gate all` (before merging; runs the corpus
  when it exists), `tools/gate cov` (branch coverage, HTML).
- `cargo bench -p hots-live` — divan benches (`benches/tracker.rs`, `benches/save.rs`).
- `nix shell nixpkgs#python3 -c python3 -I tools/extension-assets.py [HERO ...]`, from
  the dev shell (it runs cargo) — copy the panel's art and the heroes' portraits,
  talent and ability icons from the extracted game (`/mnt/Projects/HotsExtracted`) and
  write `extension/catalog.js`, `extension/talents.js` and `extension/abilities.js`;
  every hero with a talent tree when no HERO is given.
- `cargo run -p hots-data -- talents|abilities [--extracted DIR] HERO...` — the heroes'
  talent texts, or their abilities' and quests', as a JS module on stdout; what it
  cannot compute it logs and shows as `?`. Heroes by their `CHero` id (Gazlowe is
  `Tinker`). `… -- vehicles [--extracted DIR]` — the vehicles' abilities.
- `python3 tools/serve-extension.py [PORT]` (default 8766) and open
  `video_overlay.html#demo=try|uther|match|chromie|quests|dragon|hanzo&board=stats|talents&talents=<player index>&palette=colorblind|default`
  (`board` opens the scoreboard on a tab, `talents` a player's talent panel) — the page
  uses ES modules, which do not load from `file://`. Not `python3 -m http.server`:
  the browser then keeps old scripts and mixes them with the new page.
- `python3 tools/package-extension.py` — `dist/talent-peek-extension.zip` for Twitch's
  developer console: the page and every file it names, nothing else. It follows names
  written out in the sources, so never put a file's name together at run time.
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
- Talent descriptions are computed by our own parser of the game's data (`hots-data`),
  not by an outside tool such as HeroesDataParser (owner's decision, 2026-12-07).
- The extension ships every hero (owner's decision, 2026-12-07): about 1 MB of
  `talents.js` and 23 MB of talent icons, of which a viewer loads only the match's. The
  abilities too: 0.5 MB of `abilities.js`; all but 19 of their icons are talents' too.
- A sort belongs to the Stats tab: the Talents tab lists the teams unsorted, and back on
  Stats the sort returns (owner's decision, 2026-12-07).
- The scoreboard draws the streamer's row as the game draws the local player: green
  names, gold frame (owner's decision, 2026-12-07). The ability zones and the portrait
  follow the streamer's hero, in a vehicle the vehicle; without a streamer they are off, and
  so are the top bar's heroes (an observer's screen differs).
- While another hero's talents are open, that hero's abilities are drawn over the stream's
  buttons and the zones tell of them (viewers' feedback, 2026-12-22). So is that hero's
  widget (owner, 2026-12-23): round icons, two at most, on a base that hides the stream's; a
  hero without one has the bare base, and the buffs' zone is off. A streamer's active talent
  the hero has no match for is covered by the game's lock, as on an unpicked heroic, and its
  tooltip says why (owner, 2026-12-23).
- A quest on the scoreboard looks as the game's (`QuestIconImageTemplate`; owner's
  screenshot, 2026-12-23): a gold frame filled from below with the count, whole when it is
  done, the count alone when it has no end. The counts are the last rejoin save's, up to 90 s
  old (owner: good enough); the tooltip says so. Until a save has told of a picked quest it
  has a thin gold line inside its usual frame and the quest mark: a whole frame would say
  "done". Over the streamer's own widget and buffs the tooltip tells no progress: the stream
  shows the number itself, and newer.
- Every place that opens something says so in a tooltip: the score, the portraits (viewers
  feared to click, 2026-12-23).
- Texts cannot be selected (`user-select: none`): the overlay is a HUD, and Ctrl+A marked
  all of it.
- A double click on the video is the player's full screen: Twitch's helper listens for
  `dblclick` on `document`, bubbling, and tells the player. Over our controls (`CLICKABLE` in
  `overlay.js`) the stage stops it; elsewhere it stays the player's.
- A vehicle's number shows its present value alone, as the game does.
- The streamer (owner's decision, 2026-12-22, as `hots-score` finds whose win it is):
  the one player whose account has a folder `Accounts/<id>/<handle>/` on the machine.
  The watcher reports the set whenever it changes; the snapshot's `m` is the streamer's
  index in `p`. None while loading (the lobby has no accounts), in an observed match,
  or if two accounts of the machine play.
- A growing number keeps its growth, ` (+4% per level)`, though the game shows the number
  alone (owner's decision, 2026-12-22): `210 (+4% per level)`.
- Over the game's HUD the overlay draws nothing but another hero's abilities: the zones
  are invisible, over the game's buttons in the stream. The talent panel the portrait opens
  is drawn and clickable (owner's decision, 2026-12-07), its base down to the health bar, cut
  out around the portrait and, for the streamer, clear over the hero's widget: the game
  draws it under them. The game blurs the screen under the
  panel's rows; a backdrop filter would blur Firefox's text as a blend mode does, so a
  faint veil stands in.
- No keyboard shortcuts: Twitch forbids them (guidelines 2.3), so the game's Tab, Ctrl and
  Alt (owner's request, 2026-12-07) went for the review. The portrait and the score open
  the panels, a click on an ability's zone reads its tooltip whole, till the pointer leaves.
- Until a match is broadcast the page shows nothing and answers nothing; the samples of
  `demo.js` show only with `#demo=`.
- A player's name is the only link and ends in an arrow: Twitch wants a link off its site
  to look like one (4.6.2). Its tooltip is ours (`data-note` in `tips.js`), never the
  browser's `title`.
- Stacking: the talent panel lies over the scoreboard and the tooltip over everything;
  the talent panel's tooltips stand right of the whole panel, level with the anchor. An
  ability zone's stands as the game's: its bottom left corner at the zone's top right.
- The overlay must look the same in Firefox and in Chromium (viewers use both; the
  owner uses Firefox): no WebKit-only CSS such as `-webkit-mask-box-image`, and no blend
  modes (`mix-`/`background-blend-mode`) inside the scaled panel: Firefox then draws the
  whole panel through a texture and its text blurs. Colour effects are SVG filters. Check
  a change in both (headless Chromium screenshot, Firefox through geckodriver).
- License: MIT OR Apache-2.0.
- Commit and push only when the owner asks.

## Open questions

- What the files look like in observer mode.
- Whether Twitch's 5 KB counts the message or the message as escaped into the request's
  JSON (a 422 in the log would tell); `Message` counts the message.
