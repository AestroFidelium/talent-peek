// Zones over the game's own HUD in the stream: nothing is drawn over the video, a zone
// only answers the pointer. Over an ability's button it shows the ability's tooltip;
// the portrait opens the talent panel; the score at the top opens the scoreboard.
//
// Each zone's place is in the game's layout units (a 1200-unit high screen), measured on
// a 1920 x 1080 capture and checked against the layouts: the command card is centred at
// the bottom, the portrait (PortraitPanel, 246 x 216) sits in the bottom left corner.

import { abilitiesOn, abilityOfTalent, appendedTalents } from "./tips.js";

/** The abilities a key's zone tells of: on R the heroic picked, else every heroic. */
function zoneAbilities(player, key) {
  const listed = abilitiesOn(player.h, key);
  if (key !== "R") return listed;
  const picked = (player.tl ?? []).map((id) => abilityOfTalent(player.h, id)).find(Boolean);
  return picked ? [picked] : listed;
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

  /**
   * Points the zones at the hero of `players[me]`, the streamer; with no streamer only the
   * score's is on, and with no match none. `data-more` marks an ability whose tooltip has
   * more to tell on a click.
   */
  update(players, me) {
    const player = players[me];
    const picks = player?.tl ?? [];
    for (const zone of this.zones) {
      const abilities = player ? zoneAbilities(player, zone.dataset.key) : [];
      zone.hidden = abilities.length === 0;
      zone.toggleAttribute("data-more", abilities.some((a) => appendedTalents(a, picks).length > 0));
      zone.dataset.hero = player?.h ?? "";
      zone.dataset.abilities = abilities.map((ability) => ability.id).join(" ");
      zone.dataset.picks = picks.join(" ");
      zone.dataset.level = String(player?.l ?? 0);
    }
    this.element.querySelector(".zone-portrait").hidden = !player;
    this.element.querySelector(".zone-score").hidden = players.length === 0;
  }
}
