// Zones over the game's own HUD in the stream: nothing is drawn over the video, a zone
// only answers the pointer. Over an ability's button, an active talent's, the hero's own
// widget or the buffs under the health bar it shows a tooltip; the streamer's portrait and
// the heroes' at the top open the talent panel; the score opens the scoreboard, and a
// tooltip says so on each.
//
// Each zone's place is in the game's layout units (a 1200-unit high screen), measured on
// 1920 x 1080 captures and checked against the layouts: the command card is centred at the
// bottom, the portrait (PortraitPanel, 246 x 216) sits in the bottom left corner, the
// heroes' portraits run from the score outwards.

import { tell, tellPlayer } from "./anchor.js";
import { CATALOG } from "./catalog.js";
import { ACTIVE_SLOTS, heroKit, kitAtHand, vehicleKit, widgets } from "./kit.js";

/** The name of a player's hero. */
function heroName(player) {
  return CATALOG.heroes[player.h]?.name ?? player.h ?? "";
}

function make(tag, className) {
  const element = document.createElement(tag);
  element.className = `zone ${className}`;
  element.hidden = true;
  return element;
}

export class Hud {
  /**
   * `element` holds the zones that are there from the start: `.zone[data-key]` for each key,
   * `.zone-status`, `.zone-buffs`, `.zone-portrait` and `.zone-score`; those of the active
   * talents and of the heroes at the top are made here. `actions` are called on a click:
   * `score()`, and `player(index)` with whose portrait it is.
   */
  constructor(element, actions) {
    const find = (selector) => element.querySelector(selector);
    this.element = element;
    this.keys = [...element.querySelectorAll(".zone[data-key]")];
    this.actives = Array.from({ length: ACTIVE_SLOTS }, (_, slot) => {
      const zone = make("div", "zone-active");
      zone.style.setProperty("--slot", String(slot));
      return zone;
    });
    find(".hud-bottom").append(...this.actives);
    this.status = find(".zone-status");
    this.buffs = find(".zone-buffs");
    this.portrait = find(".zone-portrait");
    this.score = find(".zone-score");
    this.top = find(".hud-top");
    this.heroes = [];
    this.me = undefined;
    this.portrait.addEventListener("click", () => actions.player(this.me));
    this.score.addEventListener("click", () => actions.score());
    this.top.addEventListener("click", (event) => {
      const zone = event.target.closest(".zone-hero");
      if (zone) actions.player(Number(zone.dataset.player));
    });
  }

  /**
   * Points the zones at the match: `players` and the streamer's index `me` among them.
   * The card's zones tell of the hero of `shown`, whose talents are open, else of what the
   * streamer has at hand, a vehicle's abilities in one; where that hero has no match for an
   * active talent of the streamer's, of the lock drawn over it (command-card.js). The widget's and the buffs' are the
   * streamer's alone: another hero's are drawn (hero-widgets.js). With no streamer only the
   * score's zone is on, and with no match none.
   */
  update(players, me, shown = me) {
    this.me = me;
    const player = players[me];
    const vehicle = player && vehicleKit(player);
    if (shown === me || !player) this.tellCard(player, vehicle);
    else this.tellCard(players[shown] ?? player, null, { index: shown, covered: kitAtHand(player).actives.length });
    this.tellWidgets(vehicle || shown !== me ? undefined : player);
    this.portrait.hidden = !player;
    if (player) tellPlayer(this.portrait, player, heroName(player));
    this.score.hidden = players.length === 0;
    this.placeHeroes(player ? players : []);
  }

  /**
   * Another hero's card has their player's `index`, for how far their quests are (the stream
   * shows the streamer's), and `covered` active talents of the streamer's under it.
   */
  tellCard(player, vehicle, { index, covered = 0 } = {}) {
    const kit = vehicle ?? (player ? heroKit(player) : { keys: {}, actives: [] });
    const state = {
      hero: player?.h ?? "",
      level: player?.l ?? 0,
      upgrades: vehicle?.upgrades,
      picks: player?.tl ?? [],
      player: index,
    };
    for (const zone of this.keys) {
      tell(zone, { abilities: (kit.keys[zone.dataset.key] ?? []).map((ability) => ability.id) }, state);
    }
    this.actives.forEach((zone, slot) => {
      const talents = kit.actives.slice(slot, slot + 1);
      const locked = talents.length === 0 && slot < covered;
      tell(zone, { talents, note: locked ? "locked" : undefined }, state);
    });
  }

  tellWidgets(player) {
    const { status, buffs } = player ? widgets(player) : { status: {}, buffs: {} };
    const state = { hero: player?.h ?? "", level: player?.l ?? 0, picks: player?.tl ?? [] };
    tell(this.status, status, state);
    tell(this.buffs, buffs, state);
  }

  /** The heroes at the top: team 1 left of the score and team 2 right, each from it outwards. */
  placeHeroes(players) {
    while (this.heroes.length < players.length) {
      const zone = make("button", "zone-hero");
      zone.type = "button";
      this.heroes.push(zone);
      this.top.append(zone);
    }
    const seated = { 1: 0, 2: 0 };
    this.heroes.forEach((zone, index) => {
      const player = players[index];
      zone.hidden = !player;
      if (!player) return;
      zone.dataset.player = String(index);
      zone.dataset.side = player.t === 1 ? "left" : "right";
      zone.style.setProperty("--place", String(seated[player.t]++));
      tellPlayer(zone, player, heroName(player));
      zone.setAttribute("aria-label", `Talents of ${zone.dataset.title}`);
    });
  }
}
