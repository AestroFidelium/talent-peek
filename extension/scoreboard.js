// The scoreboard: the game's leader panel (the Tab screen) filled from a snapshot
// (crates/hots-live/src/snapshot.rs).

import { tellPlayer } from "./anchor.js";
import { CATALOG } from "./catalog.js";
import { colorize, filterSet, tint } from "./filters.js";
import { questProgress, talentProgress } from "./progress.js";

/** The levels a talent tier opens at, as the panel's header shows them. */
const TIERS = [1, 4, 7, 10, 13, 16, 20];

/**
 * The columns, in the panel's order. `best` marks the ones whose team-best value glows
 * (BestValueGrouping Team); `dash` the ones that show a zero as "-" (UseDashForZero).
 */
const COLUMNS = [
  { stat: "kills" },
  { stat: "assists" },
  { stat: "deaths" },
  { stat: "siegeDamage", best: true },
  { stat: "heroDamage", best: true },
  { stat: "healing", best: true, dash: true },
  { stat: "selfHealing", best: true, dash: true },
  { stat: "experience", best: true },
];

/** The team colours a Colorize image is mapped between: dark end, light end. */
const PALETTES = {
  default: { ally: [49, 132, 255], allyLight: [56, 225, 243], enemy: [219, 0, 64], enemyLight: [255, 110, 152] },
  colorblind: { ally: [28, 167, 234], allyLight: [37, 223, 255], enemy: [197, 104, 1], enemyLight: [246, 130, 1] },
};

/** The streamer's row line keeps BottomBorderHighlight's own Color, 8493ff. */
const SELF_LINE = [132, 147, 255];
/** The voice button's colour out of a channel, #VoiceChatColor_Default (43366D). */
const VOICE = [67, 54, 109];

/** 31480 → "31K", 9120 → "9.1K", 1234567 → "1.2M": the cells stay short. */
const COMPACT = new Intl.NumberFormat("en", { notation: "compact" });

/**
 * The palette's filters, for CSS `filter: url(#…)`. Colour effects stay filters: a blend
 * mode (mix- or background-blend-mode) inside the scaled panel makes Firefox draw the whole
 * panel through a texture, which blurs its text and shifts it by a pixel or two.
 */
export function teamFilters(palette) {
  const p = PALETTES[palette];
  const white = [255, 255, 255];
  return filterSet([
    colorize("colorize-ally", p.ally, p.allyLight),
    colorize("colorize-enemy", p.enemy, p.enemyLight),
    colorize("colorize-ally-white", p.ally, white),
    colorize("colorize-enemy-white", p.enemy, white),
    tint("tint-ally", p.ally),
    tint("tint-enemy", p.enemy),
    tint("tint-self", SELF_LINE),
    tint("tint-voice", VOICE),
  ]);
}

/** `2-Hero-1-11700908` → its Heroes Profile page, or null when there is no account. */
function profileUrl(name, account) {
  const match = /^(\d+)-Hero-\d+-(\d+)$/.exec(account ?? "");
  if (!match || !name) return null;
  const [, region, id] = match;
  return `https://www.heroesprofile.com/Player/${encodeURIComponent(name)}/${id}/${region}`;
}

/**
 * What the panel shows, from a snapshot; its `m` is the streamer's index in `p` (or
 * undefined: then the panel takes an observer's view, Blue Team over Red Team).
 */
export function view(snapshot) {
  const players = snapshot.p ?? [];
  const me = snapshot.m;
  const myTeam = me === undefined ? 1 : players[me]?.t;
  const sideOf = (team) => (team === myTeam ? "ally" : "enemy");
  const rows = players.map((p, index) => {
    const x = p.x ?? [];
    return {
      index,
      side: sideOf(p.t),
      self: index === me,
      heroId: p.h,
      hero: CATALOG.heroes[p.h] ?? { name: p.h ?? "", portrait: null },
      name: p.n ?? "",
      profile: profileUrl(p.n, p.a),
      level: p.l ?? 0,
      talents: (p.tl ?? []).map((id) => ({
        id,
        icon: CATALOG.talents[id] ?? null,
        progress: talentProgress(p, id),
      })),
      // The quests its hero has without a talent, for the panel's quest column.
      quests: (CATALOG.quests[p.h] ?? []).map((icon, i) => ({ icon, progress: questProgress(p, i) })),
      stats: {
        // Every takedown is a kill of one's own or an assist. A solo kill may be known a
        // moment before its takedown is.
        kills: p.sk ?? 0,
        assists: Math.max(0, (p.k ?? 0) - (p.sk ?? 0)),
        deaths: p.d ?? 0,
        siegeDamage: x[1] ?? 0,
        heroDamage: x[0] ?? 0,
        healing: x[2] ?? 0,
        selfHealing: x[5] ?? 0,
        experience: x[4] ?? 0,
      },
    };
  });
  // A team's takedowns are the other team's deaths; its level is its heroes' (they share it).
  const team = (side) => ({
    level: Math.max(0, ...rows.filter((r) => r.side === side).map((r) => r.level)),
    kills: rows.filter((r) => r.side !== side).reduce((sum, r) => sum + r.stats.deaths, 0),
  });
  const observer = me === undefined;
  return {
    rows,
    ally: { ...team("ally"), title: observer ? "Blue Team" : "My Team" },
    enemy: { ...team("enemy"), title: observer ? "Red Team" : "Enemy Team" },
  };
}

/**
 * Sorted by a column, all ten players by it, highest first, whatever their team; unsorted,
 * allies over enemies. Ties keep allies first, then the snapshot's order.
 */
function order(rows, sort) {
  const value = (r) => (sort ? (r.stats[sort] ?? -1) : 0);
  const team = (r) => (r.side === "ally" ? 0 : 1);
  return [...rows].sort((a, b) => value(b) - value(a) || team(a) - team(b) || a.index - b.index);
}

function bestOf(rows, side, stat) {
  return Math.max(0, ...rows.filter((r) => r.side === side).map((r) => r.stats[stat] ?? 0));
}

/** The hero's name shrinks to fit its 155 units (Options ScaleToPreventTruncation). */
function fitHeroName(element) {
  element.style.removeProperty("--h");
  const width = element.scrollWidth;
  if (width > 155) element.style.setProperty("--h", String((20 * 155) / width));
}

/**
 * Marks a talent's or a quest's slot with how far its quest is, as the game does: a gold
 * frame filled from below (QuestProgressBar), whole when it is done (QuestCompleteImage),
 * and the count at the bottom, but for a quest that is done for good.
 */
function markQuest(slot, progress) {
  if (progress) slot.dataset.progress = progress.state;
  else delete slot.dataset.progress;
  slot.querySelectorAll(".quest-frame, .quest-count").forEach((element) => element.remove());
  if (!progress || progress.state === "unknown") return;
  const { state, count, goal, goesOn } = progress;
  if (state !== "endless") {
    const frame = document.createElement("i");
    frame.className = "quest-frame";
    if (state === "open") frame.style.setProperty("--progress", String(count / goal));
    slot.append(frame);
  }
  if (state !== "done" || goesOn) {
    const label = document.createElement("span");
    label.className = "quest-count";
    label.textContent = String(count);
    slot.append(label);
  }
}

function fillRow(li, row, model) {
  const { rows } = model;
  li.dataset.player = String(row.index);
  li.dataset.side = row.side;
  li.toggleAttribute("data-self", row.self);
  li.dataset.level = String(row.level);

  const frame = li.querySelector(".portrait");
  frame.dataset.player = String(row.index);
  tellPlayer(frame, { n: row.name }, row.hero.name);
  const portrait = frame.querySelector("img");
  if (row.hero.portrait) portrait.src = row.hero.portrait;
  else portrait.removeAttribute("src");

  const heroName = li.querySelector(".hero-name");
  heroName.textContent = row.hero.name;
  fitHeroName(heroName);
  const playerName = li.querySelector(".player-name");
  playerName.textContent = row.name;
  if (row.profile) {
    playerName.href = row.profile;
    playerName.dataset.note = "profile";
    playerName.dataset.title = row.name;
    playerName.setAttribute("aria-label", `${row.name} on Heroes Profile`);
  } else {
    playerName.removeAttribute("href");
    playerName.removeAttribute("aria-label");
    delete playerName.dataset.note;
  }

  li.querySelectorAll(".value").forEach((cell, i) => {
    const { stat, best, dash } = COLUMNS[i];
    const value = row.stats[stat];
    cell.textContent = value === undefined || (dash && value === 0) ? "-" : COMPACT.format(value);
    cell.classList.toggle("best", Boolean(best) && value > 0 && value === bestOf(rows, row.side, stat));
  });

  // The bars follow the team's level (ScoreValueLink FractionalTeamLevel), whole levels here.
  const level = model[row.side].level;
  li.querySelectorAll(".progress").forEach((bar, i) => {
    const fill = (level - TIERS[i]) / (TIERS[i + 1] - TIERS[i]);
    bar.style.setProperty("--fill", String(Math.min(1, Math.max(0, fill))));
  });
  li.querySelectorAll(".talent").forEach((slot, i) => {
    const icon = slot.querySelector("img");
    const talent = row.talents[i];
    slot.dataset.state = talent ? "picked" : level >= TIERS[i] ? "open" : "locked";
    if (talent) slot.dataset.talent = talent.id;
    else delete slot.dataset.talent;
    markQuest(slot, talent?.progress);
    const src = talent ? talent.icon : "img/ui/storm_ui_ingame_leader_talent_unselected.png";
    if (src) icon.src = src;
    else icon.removeAttribute("src");
  });
  li.querySelector(".row-quests").replaceChildren(
    ...row.quests.slice(0, 2).map(({ icon: src, progress }, i) => {
      const slot = document.createElement("div");
      slot.className = "quest-slot";
      slot.dataset.hero = row.heroId;
      slot.dataset.quest = String(i);
      const icon = document.createElement("img");
      icon.alt = "";
      if (src) icon.src = src;
      slot.append(icon);
      markQuest(slot, progress);
      return slot;
    }),
  );
}

function fillTeam(element, team) {
  element.querySelector(".kills").textContent = String(team.kills);
  element.querySelector(".team-name").textContent = team.title;
  element.querySelector(".team-level").textContent = `Level ${team.level}`;
}

/** Draws `model` (from `view`) into the panel, rows sorted by `sort` (a stat or null). */
export function render(panel, model, sort) {
  const list = panel.querySelector(".rows");
  const template = document.getElementById("row");
  while (list.children.length < model.rows.length) list.append(template.content.firstElementChild.cloneNode(true));
  while (list.children.length > model.rows.length) list.lastElementChild.remove();
  order(model.rows, sort).forEach((row, i) => {
    const li = list.children[i];
    li.style.setProperty("--i", String(i));
    fillRow(li, row, model);
  });
  panel.querySelectorAll(".sort button").forEach((button) => {
    button.setAttribute("aria-pressed", String(button.dataset.stat === sort));
  });
  fillTeam(panel.querySelector(".team.ally"), model.ally);
  fillTeam(panel.querySelector(".team.enemy"), model.enemy);
}

/**
 * The panel's own controls: the sort buttons and the tabs. The sort belongs to the Stats
 * tab: the Talents tab lists the teams as they are, and back on Stats the sort is there
 * again. `changed` is called after each change, to draw the panel again.
 */
export class Scoreboard {
  constructor(panel, { sort = null, tab = "stats", changed }) {
    this.panel = panel;
    this.sort = sort;
    this.model = null;
    this.changed = changed;
    panel.dataset.tab = tab;
    panel.querySelectorAll(".sort button").forEach((button) => {
      button.addEventListener("click", () => {
        this.sort = this.sort === button.dataset.stat ? null : button.dataset.stat;
        this.draw();
      });
    });
    panel.querySelectorAll(".tab[data-tab]").forEach((button) => {
      button.addEventListener("click", () => {
        panel.dataset.tab = button.dataset.tab;
        this.draw();
      });
    });
    panel.querySelector(".close").addEventListener("click", () => this.hide());
  }

  get shown() {
    return !this.panel.hidden;
  }

  show() {
    this.panel.hidden = false;
  }

  hide() {
    this.panel.hidden = true;
  }

  /** Draws `model` (from `view`). */
  update(model) {
    this.model = model;
    this.draw();
  }

  draw() {
    if (!this.model) return;
    render(this.panel, this.model, this.panel.dataset.tab === "stats" ? this.sort : null);
    this.changed?.();
  }
}
