// The video overlay: zones over the game's HUD in the stream, the talent panel the
// portrait (or Ctrl) opens and the scoreboard the score (or Tab) opens, filled from the
// snapshots the channel broadcasts (crates/hots-live/src/snapshot.rs; `m` names the
// streamer, whose hero the HUD zones and the portrait follow).
//
// With #demo=<name> (or where the Twitch helper does not load) it shows one of demo.js's
// matches; for a look at one part, &board=<stats|talents> opens the scoreboard on a tab,
// &talents=<player index> opens a player's talent panel, &palette=<default|colorblind>
// picks the team colours.

import { DEMOS } from "./demo.js";
import { add, desaturate, filterSet, recolor, tint } from "./filters.js";
import { Hud } from "./hud.js";
import { listenForKeys } from "./keys.js";
import { listenForSnapshots } from "./live.js";
import { Scoreboard, teamFilters, view } from "./scoreboard.js";
import { TalentPanel } from "./talent-panel.js";
import { fill } from "./tips.js";
import { Tooltip } from "./tooltip.js";

/** The stream's shape: the game fills a 16:9 video, letterboxed in the player. */
const ASPECT = 16 / 9;

/**
 * The hotkey frame's arrow: Colorize with each look's AdjustmentColor (the frame's
 * HotkeyAbility … states).
 */
const ARROWS = {
  ability: [104, 77, 202],
  heroic: [202, 139, 77],
  passive: [60, 169, 151],
  active: [205, 85, 142],
};

/** The hotkey frame's DesaturationColor, a682dc. */
const DISABLED = [166, 130, 220];
/** The color="B48E4C" the texts give their quest icon. */
const QUEST = [180, 142, 76];
/** The even middle of the tier buttons' HoverImage (ShopButtonHover), which the game adds. */
const HOVER = [33, 14, 96];

/** What answers the pointer with a tooltip. */
const TIPPED = "[data-talent], [data-abilities], [data-quest], [data-tip]";

function panelFilters() {
  return filterSet([
    ...Object.entries(ARROWS).map(([look, color]) => recolor(`arrow-${look}`, color)),
    desaturate("disabled", DISABLED),
    add("hover", HOVER),
    tint("tint-quest", QUEST),
  ]);
}

/**
 * The game's Alt: held, the tooltip reads whole. The pointer's events carry it even while
 * the page has no focus; the keys are heard with it. The browser's menu must not open
 * for an Alt meant for the tooltip.
 */
function listenForAlt(tooltip) {
  const byPointer = (event) => tooltip.setFull(event.altKey);
  const byKey = (event) => {
    if (event.key !== "Alt") return;
    if (tooltip.shown) event.preventDefault();
    tooltip.setFull(event.type === "keydown");
  };
  document.addEventListener("pointermove", byPointer);
  document.addEventListener("keydown", byKey);
  document.addEventListener("keyup", byKey);
  window.addEventListener("blur", () => tooltip.setFull(false));
}

/**
 * Fits the screen to the video: the largest 16:9 rectangle centred in the frame. The
 * game scales its UI by the screen's height over 1200.
 */
function fitScreen(screen) {
  const width = Math.min(innerWidth, innerHeight * ASPECT);
  const height = width / ASPECT;
  Object.assign(screen.style, {
    left: `${(innerWidth - width) / 2}px`,
    top: `${(innerHeight - height) / 2}px`,
    width: `${width}px`,
    height: `${height}px`,
  });
  document.documentElement.style.setProperty("--k", String(height / 1200));
}

function main() {
  const params = new URLSearchParams(location.hash.slice(1));
  const palette = params.get("palette") === "default" ? "default" : "colorblind";
  document.documentElement.dataset.palette = palette;
  document.body.append(teamFilters(palette), panelFilters());
  const screen = document.querySelector(".screen");
  fitScreen(screen);
  window.addEventListener("resize", () => fitScreen(screen));

  const demo = params.has("demo") ? (DEMOS[params.get("demo")] ?? DEMOS.match) : null;
  // The latest snapshot's players and the streamer's index among them.
  let players = [];
  let me;
  // Whose talents the panel shows: their index in `players`.
  let shownTalents;

  const tooltip = new Tooltip(document.querySelector(".tooltip"), fill);
  listenForAlt(tooltip);
  // The tooltip's text is measured to place it, so the font must be there before the first.
  document.fonts.load('18px "Metronic"');
  document.fonts.addEventListener("loadingdone", () => tooltip.refresh());
  const talents = new TalentPanel(document.querySelector(".talent-panel"));
  const scoreboard = new Scoreboard(document.querySelector(".panel"), {
    sort: demo?.sort ?? null,
    tab: params.get("board") === "talents" ? "talents" : "stats",
    changed: () => tooltip.refresh(),
  });
  const toggleTalents = (index) => {
    if (talents.shown && shownTalents === index) talents.hide();
    else if (players[index]) {
      shownTalents = index;
      talents.show(players[index], index === me);
    }
    tooltip.refresh();
  };
  const toggleScoreboard = () => {
    if (scoreboard.shown) scoreboard.hide();
    else scoreboard.show();
    tooltip.refresh();
  };
  const hud = new Hud(document.querySelector(".screen"), {
    portrait: () => toggleTalents(me),
    score: toggleScoreboard,
  });

  // A player's portrait on the scoreboard opens their talents.
  scoreboard.panel.addEventListener("click", (event) => {
    const portrait = event.target.closest(".portrait[data-player]");
    if (portrait) toggleTalents(Number(portrait.dataset.player));
  });
  listenForKeys(document, {
    scoreboard: toggleScoreboard,
    talents: () => toggleTalents(me),
    close: () => {
      talents.hide();
      scoreboard.hide();
      tooltip.hide();
    },
  });
  document.addEventListener("pointerover", (event) => {
    const anchor = event.target.closest?.(TIPPED);
    if (anchor) tooltip.show(anchor);
    else tooltip.hide();
  });
  document.documentElement.addEventListener("pointerleave", () => tooltip.hide());

  const received = (snapshot) => {
    players = snapshot.p ?? [];
    me = snapshot.m;
    hud.update(players[me]);
    // The panel follows its player's level and picks; another hero in the seat (a new
    // match) closes it.
    const shown = players[shownTalents];
    if (talents.shown && shown?.h === talents.player?.h) talents.update(shown);
    else talents.hide();
    document.fonts.ready.then(() => scoreboard.update(view(snapshot)));
    tooltip.refresh();
  };
  if (demo || !listenForSnapshots(received)) received((demo ?? DEMOS.match).snapshot);
  if (params.has("board")) scoreboard.show();
  if (params.has("talents")) toggleTalents(Number(params.get("talents")));
}

main();
