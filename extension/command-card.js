// The game's command card (CommandPanel.StormLayout) drawn over the stream's while another
// hero's talents are open: the stream's buttons show the streamer's own abilities, which
// would not match what the zones over them then tell of.

import { CATALOG } from "./catalog.js";
import { ACTIVE_SLOTS, KEYS, heroKit, kitAtHand } from "./kit.js";

const MOUNT = "img/ui/storm_ui_icon_generic_mount.png";
const LOCKED = "img/ui/hud_btn_bg_ability_locked.png";

/** A button's place: the icon and the key's letter, on a backing and in a frame (the stylesheet's). */
function button(className, key) {
  const element = document.createElement("div");
  element.className = className;
  const icon = document.createElement("img");
  icon.alt = "";
  const letter = document.createElement("span");
  letter.textContent = key;
  element.append(icon, letter);
  return element;
}

/** Shows `src` in a button, or an empty button; `bare` leaves out the letter. */
function draw(element, src, bare = false) {
  const [icon, letter] = element.children;
  icon.hidden = !src;
  if (src) icon.src = src;
  letter.hidden = !src || bare;
}

export class CommandCard {
  /** `element` is the card, which this fills with its buttons. */
  constructor(element) {
    this.element = element;
    this.keys = KEYS.map((key) => {
      const place = button(key === "Z" ? "card-mount" : "card-ability", key);
      place.dataset.key = key;
      return place;
    });
    this.actives = Array.from({ length: ACTIVE_SLOTS }, (_, slot) => {
      const place = button("card-active", String(slot + 1));
      place.style.setProperty("--slot", String(slot));
      return place;
    });
    element.append(...this.keys, ...this.actives);
  }

  hide() {
    this.element.hidden = true;
  }

  /** Draws the abilities of `player` over those of `own`, the streamer. */
  show(player, own) {
    const kit = heroKit(player);
    const covered = kitAtHand(own).actives.length;
    this.element.hidden = false;
    for (const place of this.keys) {
      const abilities = kit.keys[place.dataset.key];
      const [ability] = abilities;
      // Before a heroic is picked the game locks the button.
      const locked = place.dataset.key === "R" && abilities.length > 1;
      const mount = place.dataset.key === "Z" && !ability;
      const passive = !locked && Boolean(ability?.passive);
      place.toggleAttribute("data-passive", passive);
      draw(place, (locked && LOCKED) || (mount && MOUNT) || CATALOG.abilities[ability?.id], passive);
    }
    this.actives.forEach((place, slot) => {
      const talent = kit.actives[slot];
      // The stream's own places are empty but for the streamer's active talents: where the
      // hero shown has none, the game's lock covers the streamer's.
      place.hidden = !talent && slot >= covered;
      place.toggleAttribute("data-locked", !talent);
      draw(place, talent ? CATALOG.talents[talent] : LOCKED, !talent);
    });
  }
}
