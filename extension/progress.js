// How far a player's quests are: the counters of the last rejoin save (the snapshot's `q`,
// crates/hots-live/src/snapshot.rs), read by how each quest counts (`counting` in talents.js
// and abilities.js).

import { QUESTS } from "./abilities.js";
import { TALENTS } from "./talents.js";

/** A list of `q` as pairs: each counter's place past the first one's, and its count. */
function pairs([, ...flat]) {
  return flat.flatMap((offset, i) => (i % 2 === 0 ? [[offset, flat[i + 1]]] : []));
}

/**
 * The count of a quest that came with `origin`, 0 for the hero and a talent's place in `tl`
 * from 1 on. Its counter is found by its place in the game's list of behaviors, or by its
 * rank there when the list read from the game's files has others between.
 */
function countOf(player, origin, { offset = 0, rank = 0, of = 1 } = {}) {
  const list = (player.q ?? []).find(([from]) => from === origin);
  if (!list) return undefined;
  const counts = pairs(list);
  const [, count] = counts.find(([at]) => at === offset) ?? (counts.length === of ? counts[rank] : []);
  return count;
}

/**
 * A quest under way: its `state`, `count` (whole, as the game writes it) and `goal`:
 *
 * - `unknown`: no save has told of it yet;
 * - `endless`: it has no goal;
 * - `open`: the goal is ahead, or it is a gambit, which starts at the most and falls;
 * - `done`: the goal is reached, and `goesOn` if it counts on.
 */
function progress(player, origin, { goal, goes_on: goesOn = false, gambit = false, counter }) {
  const count = countOf(player, origin, counter);
  if (count === undefined) return { state: "unknown" };
  const state = goal === undefined ? "endless" : count < goal || gambit ? "open" : "done";
  return { state, count: Math.floor(count), goal, goesOn };
}

/** How far a talent's quest is; undefined for a talent not picked or no quest. */
export function talentProgress(player, id) {
  const counting = TALENTS[id]?.counting;
  const place = (player.tl ?? []).indexOf(id);
  if (!counting || place < 0) return undefined;
  return progress(player, counting.hero ? 0 : place + 1, counting);
}

/** How far a quest is that the player's hero has from the start, by its index. */
export function questProgress(player, index) {
  const counting = QUESTS[player.h]?.[index]?.counting;
  return counting && progress(player, 0, counting);
}

/** How far the quest of an ability is: a trait may be one, listed by the same name. */
export function abilityProgress(player, ability) {
  return questProgress(player, QUESTS[player.h]?.findIndex((quest) => quest.name === ability.name));
}
