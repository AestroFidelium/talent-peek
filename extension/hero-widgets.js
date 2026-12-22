// Another hero's own widget, drawn on the talent panel's base: the stream's shows the
// streamer's. The game gives each hero's a shape of its own; here each is the round one most
// have (StandardHeroUITemplates' CircularHeroUITemplate), with the icon of what it follows.

import { tell } from "./anchor.js";
import { CATALOG } from "./catalog.js";
import { widgets } from "./kit.js";

/** Hanzo's widget shows an arrow for the Basic Attack. */
const ATTACK = "img/ui/storm_ui_hud_hanzo_arrow_basic.png";

/**
 * What the widget follows, one thing each with its icon, and the quests the hero has from
 * the start. The quests picked as talents are in the panel already.
 */
function subjects(player) {
  const { status, buffs } = widgets(player);
  return [
    ...status.abilities.map((id) => [{ abilities: [id] }, CATALOG.abilities[id]]),
    ...status.talents.map((id) => [{ talents: [id] }, CATALOG.talents[id]]),
    ...[...status.quests, ...buffs.quests].map((i) => [{ quests: [i] }, CATALOG.quests[player.h]?.[i]]),
    ...(status.note === "attack" ? [[{ note: "attack" }, ATTACK]] : []),
  ];
}

/** The widgets of `player`, for the panel; none for a hero without. */
export function heroWidgets(player) {
  const state = { hero: player.h ?? "", level: player.l ?? 0, picks: player.tl ?? [] };
  return subjects(player).map(([subject, src]) => {
    const ring = document.createElement("div");
    ring.className = "hero-widget";
    tell(ring, subject, state);
    if (src) {
      const icon = document.createElement("img");
      icon.alt = "";
      icon.src = src;
      ring.append(icon);
    }
    return ring;
  });
}
