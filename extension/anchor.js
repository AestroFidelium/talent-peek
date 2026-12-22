// What an element tells of under the pointer, as the data attributes tips.js reads.

import { abilityById } from "./kit.js";
import { appendedTalents } from "./tips.js";

/** Sets a data attribute, or removes it for undefined and "". */
function set(element, name, value) {
  if (value === undefined || value === "") delete element.dataset[name];
  else element.dataset[name] = String(value);
}

/**
 * Points `element` at its subjects, ids and indices into the hero's quests, or a note of
 * tips.js; hides it when there are none. The rest is whose they are: the hero, their level
 * and picks, a vehicle's upgrades, and the player's index, to tell how far their quests are.
 */
export function tell(element, subjects, { hero, level, upgrades, picks, player }) {
  const { abilities = [], talents = [], quests = [], note } = subjects;
  element.hidden = abilities.length + talents.length + quests.length === 0 && !note;
  set(element, "abilities", abilities.join(" "));
  set(element, "talent", talents.join(" "));
  set(element, "quest", quests.join(" "));
  set(element, "note", note);
  set(element, "upgrades", upgrades);
  set(element, "player", player);
  element.dataset.hero = hero;
  element.dataset.level = String(level);
  element.dataset.picks = picks.join(" ");
  // The tooltip has more to tell on a click.
  const more = abilities.some((id) => appendedTalents(abilityById(id), picks).length > 0);
  element.toggleAttribute("data-more", more);
}

/** Has `element` say that a click shows the talents of `player`: `Thrall · Player`. */
export function tellPlayer(element, player, hero) {
  element.dataset.note = "hero";
  element.dataset.title = player.n ? `${hero} · ${player.n}` : hero;
}
