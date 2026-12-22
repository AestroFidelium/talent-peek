// The game's talent panel (HeroTalentTreeSelectionPanel.StormLayout), the one the
// portrait opens: a tier's talents as rows over the row of tier buttons. Here it shows a
// player's whole tree, any tier a click away, with the player's picks marked.
//
// Rows and tier buttons sit in the game's layout units from the screen's bottom left
// corner (the stylesheet places them); the panel is scaled with the rest of the HUD.

import { CATALOG } from "./catalog.js";
import { heroWidgets } from "./hero-widgets.js";
import { hotkeyFrame } from "./hotkey.js";
import { isQuest } from "./kit.js";
import { describe } from "./runs.js";
import { TALENTS, TREES } from "./talents.js";

/** The rows the panel has room for (TalentTreeButton0 … 4). */
const ROWS = 5;

/**
 * Which tier opens with the panel: the first the player may pick in and has not, else the
 * last picked, else the first.
 */
export function openingTier(tree, level, picked) {
  const open = tree.findIndex((tier, i) => tier.level <= level && !picked[i]);
  if (open >= 0) return open;
  return Math.max(0, picked.filter(Boolean).length - 1);
}

/**
 * Each talent of a tier with how its row looks: `picked`; `unavailable`, when another is
 * picked or its requirement is not met; `available`, when the player may pick it; or
 * `preview`, when the tier is not open yet.
 */
export function tierRows(tree, index, level, picked) {
  const tier = tree[index];
  if (!tier) return [];
  const chosen = picked[index];
  const all = new Set(picked.filter(Boolean));
  return tier.talents.map((talent) => {
    const met = !talent.requires || talent.requires.some((id) => all.has(id));
    const open = tier.level <= level ? "available" : "preview";
    return { id: talent.id, state: chosen === talent.id ? "picked" : chosen || !met ? "unavailable" : open };
  });
}

/** A player's picks by tier index: the snapshot's `tl`, matched to the tree's tiers. */
export function picksByTier(tree, picks) {
  return tree.map((tier) => tier.talents.find((talent) => picks.includes(talent.id))?.id);
}

export class TalentPanel {
  /**
   * `element` is the panel's section, with its `.talent-rows` list, `.talent-tiers` and
   * `.talent-widgets`.
   */
  constructor(element) {
    this.element = element;
    this.rows = element.querySelector(".talent-rows");
    this.tiers = element.querySelector(".talent-tiers");
    this.widgets = element.querySelector(".talent-widgets");
    this.owner = element.querySelector(".talent-owner");
    this.player = null;
    this.own = false;
    this.tier = 0;
    this.tiers.addEventListener("click", (event) => {
      const button = event.target.closest("button[data-tier]");
      if (!button) return;
      this.tier = Number(button.dataset.tier);
      this.draw();
    });
  }

  get shown() {
    return !this.element.hidden;
  }

  /**
   * Opens on `player` (a snapshot player), at the tier the game would open at; `own` when
   * it is the streamer's, whose name and widget the panel then leaves to the stream.
   */
  show(player, own = false) {
    this.player = player;
    this.own = own;
    this.element.toggleAttribute("data-own", own);
    const tree = TREES[player.h] ?? [];
    this.tier = openingTier(tree, player.l ?? 0, picksByTier(tree, player.tl ?? []));
    this.element.hidden = false;
    this.draw();
  }

  hide() {
    this.element.hidden = true;
  }

  /** A newer snapshot of the player shown: their level and picks, the tier kept. */
  update(player) {
    if (!player || player.h !== this.player?.h) return;
    this.player = player;
    this.draw();
  }

  draw() {
    const player = this.player;
    if (!player) return;
    const tree = TREES[player.h] ?? [];
    const level = player.l ?? 0;
    const picked = picksByTier(tree, player.tl ?? []);
    const hero = CATALOG.heroes[player.h]?.name ?? player.h ?? "";
    this.owner.textContent = player.n ? `${hero} · ${player.n}` : hero;

    const rows = tierRows(tree, this.tier, level, picked).slice(0, ROWS);
    this.element.style.setProperty("--rows", String(rows.length));
    this.element.dataset.level = String(level);
    this.rows.replaceChildren(...rows.map((row, i) => this.row(row, rows.length - 1 - i, level)));
    this.tiers.replaceChildren(
      ...tree.map((tier, i) => this.tierButton(tier, i, level, picked[i])),
    );
    this.widgets.replaceChildren(...(this.own ? [] : heroWidgets(player)));
  }

  /** A talent's row, `slot` rows above the bottom one. */
  row({ id, state }, slot, level) {
    const talent = TALENTS[id];
    const li = document.createElement("li");
    li.className = "talent-row";
    li.dataset.state = state;
    li.dataset.talent = id;
    li.style.setProperty("--slot", String(slot));
    const icon = document.createElement("img");
    icon.className = "talent-row-icon";
    icon.alt = "";
    if (CATALOG.talents[id]) icon.src = CATALOG.talents[id];
    const frame = document.createElement("i");
    frame.className = "talent-row-frame";
    const name = document.createElement("span");
    name.className = "t talent-row-name";
    name.textContent = talent?.name ?? id;
    const short = document.createElement("span");
    short.className = "talent-row-short";
    short.append(...describe(talent?.short ?? [], level));
    li.append(icon, frame, name, short);
    if (talent?.hotkey) li.append(hotkeyFrame(talent.hotkey));
    return li;
  }

  /**
   * A tier's button: its level, or the icon of the talent picked in it, framed as a quest
   * if it is one. One the player may pick in calls for it (`data-open`).
   */
  tierButton(tier, index, level, pick) {
    const button = document.createElement("button");
    button.type = "button";
    button.className = "talent-tier";
    button.dataset.tier = String(index);
    button.toggleAttribute("data-shown", index === this.tier);
    button.toggleAttribute("data-open", !pick && tier.level <= level);
    button.style.setProperty("--tier", String(index));
    button.setAttribute("aria-label", `Level ${tier.level}`);
    button.setAttribute("aria-pressed", String(index === this.tier));
    if (pick) button.dataset.talent = pick;
    if (pick && CATALOG.talents[pick]) {
      const icon = document.createElement("img");
      icon.alt = "";
      icon.src = CATALOG.talents[pick];
      button.append(icon);
      if (isQuest(pick)) button.dataset.mark = "quest";
    } else {
      const label = document.createElement("span");
      label.className = "t talent-tier-level";
      label.textContent = String(tier.level);
      button.append(label);
    }
    return button;
  }
}
