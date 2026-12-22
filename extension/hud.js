// Zones over the game's own HUD in the stream: nothing is drawn over the video, a zone
// only answers the pointer. Over an ability's button it shows the ability's tooltip;
// the portrait opens the talent panel; the score at the top opens the scoreboard.
//
// Each zone's place is in the game's layout units (a 1200-unit high screen), measured on
// a 1920 x 1080 capture and checked against the layouts: the command card is centred at
// the bottom, the portrait (PortraitPanel, 246 x 216) sits in the bottom left corner.

import { abilitiesOn, abilityOfTalent } from "./tips.js";

/** The abilities a key's zone tells of, by id: the heroic picked, else every heroic. */
export function zoneAbilities(player, key) {
  const listed = abilitiesOn(player.h, key);
  if (key !== "R") return listed.map((ability) => ability.id);
  const picked = (player.tl ?? []).map((id) => abilityOfTalent(player.h, id)).find(Boolean);
  return picked ? [picked.id] : listed.map((ability) => ability.id);
}

export class Hud {
  /**
   * `element` holds the zones: `.zone[data-key]` for each key, `.zone-portrait` and
   * `.zone-score`. `actions` are called on a click: `portrait()` and `score()`.
   */
  constructor(element, actions) {
    this.element = element;
    this.zones = [...element.querySelectorAll(".zone[data-key]")];
    element.querySelector(".zone-portrait").addEventListener("click", () => actions.portrait());
    element.querySelector(".zone-score").addEventListener("click", () => actions.score());
  }

  /** Points the zones at the streamer's hero; with no streamer, the ability zones are off. */
  update(player) {
    for (const zone of this.zones) {
      const ids = player ? zoneAbilities(player, zone.dataset.key) : [];
      zone.hidden = ids.length === 0;
      zone.dataset.hero = player?.h ?? "";
      zone.dataset.abilities = ids.join(" ");
      zone.dataset.picks = (player?.tl ?? []).join(" ");
      zone.dataset.level = String(player?.l ?? 0);
    }
    this.element.querySelector(".zone-portrait").hidden = !player;
  }
}
