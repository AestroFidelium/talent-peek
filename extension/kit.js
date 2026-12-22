// What a player has at hand: the abilities on the keys of the command card, the active
// talents over it, and what the hero's own widget and the buffs under the health bar tell
// of. The zones over the game's HUD (hud.js) and the card drawn for another hero
// (command-card.js) both show this.

import { ABILITIES, QUESTS } from "./abilities.js";
import { STATUS } from "./status.js";
import { TALENTS } from "./talents.js";
import { VEHICLES } from "./vehicles.js";

/** The command card's keys: the abilities, then the mount. */
export const KEYS = ["Q", "W", "E", "R", "D", "Z"];
/** The places for active talents over the abilities. */
export const ACTIVE_SLOTS = 6;

const BY_ID = new Map(
  [ABILITIES, VEHICLES].flatMap((of) => Object.values(of).flat()).map((ability) => [ability.id, ability]),
);

/** An ability of a hero or a vehicle by its id, or undefined. */
export function abilityById(id) {
  return BY_ID.get(id);
}

/** The abilities on each key, of a hero (`ABILITIES[hero]`) or a vehicle, in their order. */
function byKey(abilities) {
  return Object.fromEntries(KEYS.map((key) => [key, abilities.filter((ability) => ability.key === key)]));
}

/**
 * A player's hero at hand: `keys`, the abilities on each key, on R the heroic picked, else
 * every heroic there is to pick; and `actives`, the ids of the picked talents that are
 * activated by keys of their own.
 */
export function heroKit(player) {
  const keys = byKey(ABILITIES[player.h] ?? []);
  const picks = player.tl ?? [];
  // A heroic's talent names its ability; Varian's Twin Blades of Fury is one by the same id.
  const picked = picks.map((id) => abilityById(TALENTS[id]?.ability ?? id));
  const heroic = picked.find((ability) => ability?.key === "R");
  if (heroic) keys.R = [heroic];
  return { keys, actives: picks.filter((id) => TALENTS[id]?.hotkey.label === "Active") };
}

/** What the player drives (the snapshot's `v`: the vehicle and its upgrades), or null. */
export function vehicleKit(player) {
  const [vehicle, upgrades] = player.v ?? [];
  if (!VEHICLES[vehicle]) return null;
  return { keys: byKey(VEHICLES[vehicle]), actives: [], upgrades: upgrades ?? 0 };
}

/** What the player's command card holds now: the vehicle's kit in one, else the hero's. */
export function kitAtHand(player) {
  return vehicleKit(player) ?? heroKit(player);
}

/**
 * What the hero's own widget tells of (status.js), with the talents only when picked, and
 * what is left for the buffs: the quests under way that the widget does not follow. Each is
 * `{ abilities, talents, quests, note }`, ids and indices into the hero's quests.
 */
export function widgets(player) {
  const picks = player.tl ?? [];
  const followed = STATUS[player.h] ?? [];
  const quests = QUESTS[player.h] ?? [];
  const abilities = followed.filter((id) => BY_ID.has(id));
  const status = {
    abilities,
    talents: followed.filter((id) => picks.includes(id)),
    quests: followed.includes("quest") ? [...quests.keys()] : [],
    note: followed.includes("attack") ? "attack" : undefined,
  };
  // A trait that is a quest is in both lists, under one name.
  const told = new Set(abilities.map((id) => abilityById(id).name));
  const buffs = {
    abilities: [],
    talents: picks.filter((id) => isQuest(id) && !followed.includes(id)),
    quests: [...quests.keys()].filter((i) => !status.quests.includes(i) && !told.has(quests[i].name)),
  };
  return { status, buffs };
}

/** Whether a talent is a quest. */
export function isQuest(talentId) {
  return TALENTS[talentId]?.hotkey.mark === "quest";
}
