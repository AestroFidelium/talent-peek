// What the game's tooltips and talent rows say, drawn from the generated modules:
// a talent's or an ability's texts (talents.js, abilities.js) and the hotkey frame
// (HeroAbilHotkeyFrame) that names the key a talent or an ability belongs to.

import { ABILITIES } from "./abilities.js";
import { TALENTS } from "./talents.js";

/** The texts' quest icon, @UI/StormTalentInTextQuestIcon. */
const QUEST_ICON = "img/ui/storm_ui_ingame_talentpanel_upgrade_quest_icon.png";

/** A text's runs (talents.js, abilities.js) as nodes: coloured runs and the quest icon. */
export function describe(runs) {
  return runs.map((run) => {
    if (run.icon === "quest") {
      const icon = document.createElement("img");
      icon.src = QUEST_ICON;
      icon.alt = "";
      return icon;
    }
    if (!run.color) return document.createTextNode(run.text);
    const span = document.createElement("span");
    span.style.color = `#${run.color}`;
    span.textContent = run.text;
    return span;
  });
}

/** Whether a text holds a quest: the quest icon, or `Quest:` written out. */
export function hasQuest(runs) {
  return runs.some((run) => run.icon === "quest" || /\bQuest:/.test(run.text ?? ""));
}

/**
 * Whether an ability is a quest the hero completes by level alone (Stitches's Hook at
 * 13, Maiev's Vault at 20): the game shows it in the quest column, though its text has
 * no quest mark. Only one on a key: Stitches's Helping Hand, which shares Hook's text,
 * is not shown.
 */
function hasLevelQuest(ability) {
  // The number is a run of its own (it is coloured), so the runs are read as one text.
  const text = ability.text.map((run) => run.text ?? "").join("");
  return Boolean(ability.key) && /\bafter reaching level \d+/i.test(text);
}

/**
 * The hotkey frame: `label` (Q … Z, Trait, Active, Passive) in its frame, after the
 * upgrade arrow or the quest mark. The frame's look follows the label: a heroic's, an
 * active's, a passive's, else an ability's (the frame's HotkeyHeroic … states).
 */
export function hotkeyFrame({ label, mark }) {
  const frame = document.createElement("span");
  frame.className = "hotkey";
  frame.dataset.look =
    label === "R" ? "heroic" : label === "Active" ? "active" : label === "Passive" ? "passive" : "ability";
  if (mark) frame.dataset.mark = mark;
  const text = document.createElement("span");
  text.className = "hotkey-label";
  text.textContent = label;
  frame.append(document.createElement("i"), text);
  return frame;
}

/** The hero's abilities on a key (Q … Z), in the hero-select screen's order. */
export function abilitiesOn(hero, key) {
  return (ABILITIES[hero] ?? []).filter((ability) => ability.key === key);
}

/** The ability a talent is (a heroic), as abilities.js has it, or undefined. */
export function abilityOfTalent(hero, talentId) {
  const id = TALENTS[talentId]?.ability;
  return id && (ABILITIES[hero] ?? []).find((ability) => ability.id === id);
}

/** The hero's built-in quests: abilities whose text holds one (Jaina's Frostbite) or level ones. */
export function baselineQuests(hero, picked) {
  const heroics = new Set(picked.map((id) => TALENTS[id]?.ability).filter(Boolean));
  return (ABILITIES[hero] ?? []).filter(
    // A heroic's quest is the hero's only once the heroic is picked.
    (ability) =>
      (hasQuest(ability.text) || hasLevelQuest(ability)) &&
      (ability.key !== "R" || heroics.has(ability.id)),
  );
}

/** Fills the tooltip with a talent's name and description. */
export function fillTalent(tooltip, talent) {
  tooltip.dataset.kind = "talent";
  tooltip.querySelector(".tooltip-name").replaceChildren(talent.name);
  tooltip.querySelector(".tooltip-lines").replaceChildren();
  tooltip.querySelector(".tooltip-text").replaceChildren(...describe(talent.text));
}

/**
 * Fills the tooltip with abilities, one after the other (both heroics before one is
 * picked): each with its name and hotkey frame, cost, cooldown and description.
 */
export function fillAbilities(tooltip, abilities) {
  tooltip.dataset.kind = "ability";
  const [first, ...rest] = abilities;
  const head = (ability) =>
    ability.key ? [ability.name, hotkeyFrame({ label: ability.key === "D" ? "Trait" : ability.key })] : [ability.name];
  const lines = (ability) =>
    [ability.cost, ability.cooldown].filter(Boolean).map((line) => {
      const p = document.createElement("p");
      p.className = "tooltip-line";
      p.append(...describe(line));
      return p;
    });
  tooltip.querySelector(".tooltip-name").replaceChildren(...head(first));
  tooltip.querySelector(".tooltip-lines").replaceChildren(...lines(first));
  const text = tooltip.querySelector(".tooltip-text");
  text.replaceChildren(...describe(first.text));
  for (const ability of rest) {
    const name = document.createElement("span");
    name.className = "t tooltip-name tooltip-more";
    name.append(...head(ability));
    text.append(name, ...lines(ability), ...describe(ability.text));
  }
}

/**
 * Fills the tooltip with what `anchor` says, by its data attributes: a talent
 * (`data-talent`), a hero's abilities (`data-hero` and `data-abilities`, ids apart by
 * spaces) or a line of the game's (`data-tip`, catalog.js `tips`). False when it says
 * nothing.
 */
export function fill(anchor, tooltip, lines) {
  const talent = TALENTS[anchor.dataset.talent];
  if (talent) {
    fillTalent(tooltip, talent);
    return true;
  }
  if (anchor.dataset.abilities) {
    const listed = ABILITIES[anchor.dataset.hero] ?? [];
    const ids = anchor.dataset.abilities.split(" ");
    const abilities = ids.map((id) => listed.find((ability) => ability.id === id)).filter(Boolean);
    if (abilities.length === 0) return false;
    fillAbilities(tooltip, abilities);
    return true;
  }
  const line = lines[anchor.dataset.tip];
  if (line) {
    fillLine(tooltip, line);
    return true;
  }
  return false;
}

/** Fills the tooltip with one line of the game's (catalog.js `tips`). */
export function fillLine(tooltip, line) {
  tooltip.dataset.kind = "text";
  tooltip.querySelector(".tooltip-name").replaceChildren();
  tooltip.querySelector(".tooltip-lines").replaceChildren();
  tooltip.querySelector(".tooltip-text").textContent = line;
}
