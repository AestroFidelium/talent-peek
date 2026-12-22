// What the tooltips say, drawn from the generated modules: a talent's, a hero's or a
// vehicle's abilities' (CommandTooltip) with what the picked talents add to them, a hero's
// quest's, how far the player's quests are, the lines of the game's buttons, and a few notes
// of our own.

import { QUESTS } from "./abilities.js";
import { CATALOG } from "./catalog.js";
import { abilityById } from "./kit.js";
import { abilityProgress, questProgress, talentProgress } from "./progress.js";
import { coloured, describe } from "./runs.js";
import { TALENTS } from "./talents.js";

/** The name of an appended talent, and the hint's key word (StandardTooltipUpgrade). */
const UPGRADE = "e1c72c";
const UPGRADE_KEY = "00f0ff";

/**
 * Our own notes, where the game has no text: what a click does, so that nobody fears to
 * break something with one, the lock over an active talent of the streamer's, and Hanzo's
 * widget.
 */
const NOTES = {
  attack: {
    name: "Basic Attack",
    text: [{ text: "Shows when the next Basic Attack is ready." }],
  },
  hero: {
    name: "Hero",
    text: [
      {
        text: "Click to see this hero's talents and abilities, click again to close them. Only you see them.",
      },
    ],
  },
  locked: {
    name: "No Active Talent",
    text: [
      {
        text: "This hero has no active talent here. The streamer's hero has one, and the lock covers it.",
      },
    ],
  },
  score: {
    name: "Match Statistics",
    text: [
      {
        text: "Click to see everyone's kills, damage, healing and talents, click again to close them. Only you see them.",
      },
    ],
  },
  profile: {
    name: "Heroes Profile",
    text: [
      {
        text: "Click to open this player's page on heroesprofile.com, with their match history and statistics. It opens in a new tab.",
      },
    ],
  },
};

/** The talents whose texts an ability's tooltip adds, given the picks. */
export function appendedTalents(ability, picks) {
  return (ability.appended ?? [])
    .filter((talents) => talents.some((id) => picks.includes(id)))
    .map(([id]) => TALENTS[id])
    .filter(Boolean);
}

function paragraph(className, nodes) {
  const p = document.createElement("p");
  p.className = className;
  p.append(...nodes);
  return p;
}

/** The tooltip's first line: the name and, for what a key uses, the key: `(Q)`. */
function header(name, key) {
  const label = document.createElement("span");
  label.className = "tooltip-label";
  label.textContent = name;
  const nodes = [label];
  if (key) {
    const hotkey = document.createElement("span");
    hotkey.textContent = `(${key})`;
    nodes.push(hotkey);
  }
  return paragraph("t tooltip-name", nodes);
}

/**
 * How far a quest is, from the last rejoin save: the game writes one about every 90 seconds.
 * One that is done for good stays as it is.
 */
function progressLine({ state, count, goal, goesOn }) {
  if (state === "unknown") return "Quest Progress: not known yet";
  if (state === "done" && !goesOn) return "Quest Progress: complete";
  const reached = { endless: `${count}`, open: `${count} / ${goal}`, done: `${count}, complete at ${goal}` };
  return `Quest Progress: ${reached[state]}\nUp to 90 seconds old`;
}

/** The line of a quest's progress, if there is one to tell of. */
function progressNodes(progress) {
  return progress ? [paragraph("tooltip-line tooltip-progress", [progressLine(progress)])] : [];
}

/** A name and a text, a talent's, a quest's or a note's, and a quest's progress between. */
function titled({ name, text, progress }, level) {
  return [header(name), ...progressNodes(progress), paragraph("tooltip-text", describe(text, level))];
}

/**
 * An ability: its name and key, cost, cooldown, how far it is if it is a quest, and its
 * description, then the picked talents that change it, each in short with a hint that a
 * click tells more, or whole (`full`).
 * (The game's hint is "Hold (Alt)"; Twitch allows no keyboard shortcuts.)
 */
function abilityNodes(ability, { level, picks, full, player }) {
  const lines = [ability.cost, ability.cooldown].filter(Boolean);
  const talents = appendedTalents(ability, picks);
  const nodes = [
    header(ability.name, ability.passive ? null : ability.key),
    ...lines.map((line) => paragraph("tooltip-line", describe(line, level))),
    ...progressNodes(abilityProgress(player, ability)),
    paragraph("tooltip-text", describe(ability.text, level)),
    ...talents.map((talent) =>
      paragraph("tooltip-text tooltip-appended", [
        coloured(`[${talent.name}]`, UPGRADE),
        " ",
        ...describe((!full && talent.short) || talent.text, level),
      ]),
    ),
  ];
  if (talents.length > 0 && !full) {
    nodes.push(
      paragraph("tooltip-line tooltip-hint", [coloured("Click", UPGRADE_KEY), " for more information"]),
    );
  }
  return nodes;
}

/** What answers the pointer with a tooltip: the attributes `fill` reads. */
export const TIPPED = "[data-talent], [data-abilities], [data-quest], [data-note], [data-tip]";

/**
 * Fills the tooltip with what `anchor` says, by its data attributes, where ids stand apart
 * by spaces: abilities (`data-abilities`, with the `data-picks` that change them), quests of
 * a hero (`data-hero` and `data-quest`, their indices), talents (`data-talent`) and a note of
 * ours (`data-note`, under the anchor's own `data-title` if it has one), one under another; or
 * a line of the game's (`data-tip`, catalog.js `tips`). The numbers are those of the level the
 * anchor stands in (`data-level`), a vehicle's those of its `data-upgrades`; the quests'
 * progress is that of the one of `players` it stands in (`data-player`, their index). False
 * when it says nothing.
 */
export function fill(anchor, tooltip, full, players) {
  const { hero, note, picks, tip, title, upgrades } = anchor.dataset;
  const listed = (name) => anchor.dataset[name]?.split(" ") ?? [];
  // On the loading screen a hero has no level yet; the match starts at 1.
  const level = Math.max(1, Number(anchor.closest("[data-level]")?.dataset.level ?? 0));
  const player = players[anchor.closest("[data-player]")?.dataset.player] ?? {};
  const state = { level: Number(upgrades ?? level), picks: picks?.split(" ") ?? [], full, player };
  const abilities = listed("abilities").map(abilityById).filter(Boolean);
  const texts = [
    ...listed("quest").map(
      (index) => QUESTS[hero]?.[index] && { ...QUESTS[hero][index], progress: questProgress(player, index) },
    ),
    ...listed("talent").map((id) => TALENTS[id] && { ...TALENTS[id], progress: talentProgress(player, id) }),
    NOTES[note] && { ...NOTES[note], name: title ?? NOTES[note].name },
  ].filter(Boolean);
  const nodes = [
    ...abilities.flatMap((ability) => abilityNodes(ability, state)),
    ...texts.flatMap((text) => titled(text, level)),
  ];
  if (nodes.length > 0) {
    tooltip.dataset.kind = abilities.length > 0 ? "ability" : "talent";
  } else if (CATALOG.tips[tip]) {
    tooltip.dataset.kind = "text";
    nodes.push(paragraph("tooltip-text", [CATALOG.tips[tip]]));
  }
  tooltip.replaceChildren(...nodes);
  return nodes.length > 0;
}
