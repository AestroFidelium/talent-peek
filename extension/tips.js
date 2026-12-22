// What the game's tooltips say, drawn from the generated modules: a talent's, a hero's
// abilities' (CommandTooltip) with what the picked talents add to them, a hero's quest's,
// and the lines of the game's buttons.

import { ABILITIES, QUESTS } from "./abilities.js";
import { CATALOG } from "./catalog.js";
import { coloured, describe } from "./runs.js";
import { TALENTS } from "./talents.js";

/** The name of an appended talent, and the hint's key word (StandardTooltipUpgrade). */
const UPGRADE = "e1c72c";
const UPGRADE_KEY = "00f0ff";

/** The hero's abilities on a key (Q … Z), in the hero-select screen's order. */
export function abilitiesOn(hero, key) {
  return (ABILITIES[hero] ?? []).filter((ability) => ability.key === key);
}

/** The ability a talent is (a heroic), as abilities.js has it, or undefined. */
export function abilityOfTalent(hero, talentId) {
  const id = TALENTS[talentId]?.ability;
  return id && (ABILITIES[hero] ?? []).find((ability) => ability.id === id);
}

/** The quests the hero has from the start, as abilities.js has them. */
function questsOf(hero) {
  return QUESTS[hero] ?? [];
}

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

/** A name and a text: a talent's, or a quest's. */
function titled({ name, text }, level) {
  return [header(name), paragraph("tooltip-text", describe(text, level))];
}

/**
 * An ability: its name and key, cost, cooldown and description, then the picked talents
 * that change it, each in short with a hint that a click tells more, or whole (`full`).
 * (The game's hint is "Hold (Alt)"; Twitch allows no keyboard shortcuts.)
 */
function abilityNodes(ability, { level, picks, full }) {
  const lines = [ability.cost, ability.cooldown].filter(Boolean);
  const talents = appendedTalents(ability, picks);
  const nodes = [
    header(ability.name, ability.passive ? null : ability.key),
    ...lines.map((line) => paragraph("tooltip-line", describe(line, level))),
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

/**
 * Fills the tooltip with what `anchor` says, by its data attributes: a talent
 * (`data-talent`), a hero's quest (`data-hero` and its index, `data-quest`), a hero's
 * abilities (`data-hero` and `data-abilities`, with the `data-picks` that change them; ids
 * apart by spaces) or a line of the game's (`data-tip`, catalog.js `tips`). The numbers are
 * those of the level the anchor stands in (`data-level`). False when it says nothing.
 */
export function fill(anchor, tooltip, full) {
  const { talent, quest, hero, abilities, picks, tip } = anchor.dataset;
  // On the loading screen a hero has no level yet; the match starts at 1.
  const level = Math.max(1, Number(anchor.closest("[data-level]")?.dataset.level ?? 0));
  const show = (kind, nodes) => {
    tooltip.dataset.kind = kind;
    tooltip.replaceChildren(...nodes);
    return true;
  };
  if (TALENTS[talent]) return show("talent", titled(TALENTS[talent], level));
  if (quest && questsOf(hero)[quest]) return show("talent", titled(questsOf(hero)[quest], level));
  if (abilities) {
    const ids = abilities.split(" ");
    const listed = (ABILITIES[hero] ?? []).filter((ability) => ids.includes(ability.id));
    const state = { level, picks: picks?.split(" ") ?? [], full };
    if (listed.length > 0) return show("ability", listed.flatMap((ability) => abilityNodes(ability, state)));
  }
  if (CATALOG.tips[tip]) return show("text", [paragraph("tooltip-text", [CATALOG.tips[tip]])]);
  return false;
}
