// The video overlay: zones over the game's HUD in the stream, the talent panel a hero's
// portrait opens and the scoreboard the score opens, filled from the snapshots the channel
// broadcasts (crates/hots-live/src/snapshot.rs; `m` names the streamer, whose hero the HUD
// zones and the portrait follow). While another hero's talents are open, the ability buttons
// show that hero's. Until a match is broadcast the page shows nothing.
//
// With #demo=<name> it shows one of demo.js's matches; for a look at one part,
// &board=<stats|talents> opens the scoreboard on a tab, &talents=<player index> opens a
// player's talent panel, &palette=<default|colorblind> picks the team colours.

import { CommandCard } from "./command-card.js";
import { add, desaturate, filterSet, recolor, tint } from "./filters.js";
import { Hud } from "./hud.js";
import { listenForSnapshots } from "./live.js";
import { Scoreboard, teamFilters, view } from "./scoreboard.js";
import { TalentPanel } from "./talent-panel.js";
import { TIPPED, fill } from "./tips.js";
import { Tooltip } from "./tooltip.js";

/** Where a click is ours: the panels, and the zones that open them or tell more. */
const CLICKABLE = "button, .panel, .talent-panel, [data-more]";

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

function panelFilters() {
  return filterSet([
    ...Object.entries(ARROWS).map(([look, color]) => recolor(`arrow-${look}`, color)),
    desaturate("disabled", DISABLED),
    add("hover", HOVER),
    tint("tint-quest", QUEST),
  ]);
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

/** A sample match to look at the page without Twitch; demo.js is not in Twitch's package. */
async function sample(name) {
  const { DEMOS } = await import("./demo.js");
  return DEMOS[name] ?? DEMOS.match;
}

async function main() {
  const params = new URLSearchParams(location.hash.slice(1));
  const palette = params.get("palette") === "default" ? "default" : "colorblind";
  document.documentElement.dataset.palette = palette;
  document.body.append(teamFilters(palette), panelFilters());
  const screen = document.querySelector(".screen");
  fitScreen(screen);
  window.addEventListener("resize", () => fitScreen(screen));

  const demo = params.has("demo") ? await sample(params.get("demo")) : null;
  // The latest snapshot's players and the streamer's index among them.
  let players = [];
  let me;
  // Whose talents the panel shows: their index in `players`.
  let shownTalents;

  const tooltip = new Tooltip(document.querySelector(".tooltip"), (anchor, element, full) =>
    fill(anchor, element, full, players),
  );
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
      talents.element.dataset.player = String(index);
      talents.show(players[index], index === me);
    }
    drawHud();
    // What the hint over the portrait told of is done.
    tooltip.hide();
  };
  const toggleScoreboard = () => {
    if (scoreboard.shown) scoreboard.hide();
    else scoreboard.show();
    tooltip.hide();
  };
  const hud = new Hud(screen, { player: toggleTalents, score: toggleScoreboard });
  const card = new CommandCard(document.querySelector(".command-card"));
  // The HUD tells of the hero whose talents are open; the stream's buttons show the
  // streamer's, so for another hero theirs are drawn over them.
  const drawHud = () => {
    const shown = talents.shown ? shownTalents : me;
    hud.update(players, me, shown);
    if (players[me] && players[shown] && shown !== me) card.show(players[shown], players[me]);
    else card.hide();
    // The panel's base clears over the streamer's widget.
    talents.element.toggleAttribute("data-widget", !hud.status.hidden);
  };

  // A player's portrait on the scoreboard opens their talents.
  scoreboard.panel.addEventListener("click", (event) => {
    const portrait = event.target.closest(".portrait[data-player]");
    if (portrait) toggleTalents(Number(portrait.dataset.player));
  });
  // The game reads a tooltip whole while Alt is held; Twitch allows no keyboard shortcuts.
  hud.element.addEventListener("click", (event) => {
    if (event.target.closest("[data-abilities]")) tooltip.toggleFull();
  });
  // Twitch's helper hears of a double click on the document and the player goes to full
  // screen and back, as over the bare video. Two quick clicks on ours are not meant for it.
  document.querySelector(".stage").addEventListener("dblclick", (event) => {
    if (event.target.closest(CLICKABLE)) event.stopPropagation();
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
    if (players.length === 0) scoreboard.hide();
    // The panel follows its player's level and picks; another hero in the seat (a new
    // match) closes it.
    const shown = players[shownTalents];
    if (talents.shown && shown?.h === talents.player?.h) talents.update(shown);
    else talents.hide();
    drawHud();
    document.fonts.ready.then(() => scoreboard.update(view(snapshot)));
    tooltip.refresh();
  };
  if (demo) received(demo.snapshot);
  else listenForSnapshots(received);
  if (params.has("board")) scoreboard.show();
  if (params.has("talents")) toggleTalents(Number(params.get("talents")));
}

main();
