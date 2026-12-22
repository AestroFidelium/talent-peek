// The game's tooltip (StandardTooltip.StormLayout): one element outside the panels that
// shows what the anchor under the pointer says. Where it stands is up to the closest
// `data-tip-side` around the anchor:
//
// - `corner` (the command card): its bottom left corner at the anchor's top right one, as
//   the game places a command's tooltip;
// - `right` (the talent panel): right of that whole element, level with the anchor, so it
//   covers none of the element's other anchors;
// - none: centred above the anchor (the scoreboard's buttons anchor theirs TopCenter), or
//   below it when the screen has no room above.
//
// It is kept inside the screen, and fades in and out (StandardTooltip's FadeTime, in the
// stylesheet).

/** Between an anchor and its tooltip, in layout units. */
const GAP = 8;

export class Tooltip {
  /**
   * `element` is the tooltip. `describe(anchor, element, full)` fills it with what
   * `anchor` says, whole when `full`, and returns whether it says anything.
   */
  constructor(element, describe) {
    this.element = element;
    this.describe = describe;
    this.anchor = null;
    this.full = false;
  }

  get shown() {
    return this.anchor !== null;
  }

  /** Shows what `anchor` says; hides the tooltip when it says nothing. */
  show(anchor) {
    if (anchor === this.anchor) return;
    if (!this.describe(anchor, this.element, this.full)) {
      this.hide();
      return;
    }
    this.anchor = anchor;
    this.place(anchor);
    this.element.classList.add("shown");
  }

  /** Whether texts read whole (the game's Alt). */
  setFull(full) {
    if (full === this.full) return;
    this.full = full;
    this.refresh();
  }

  hide() {
    this.anchor = null;
    this.element.classList.remove("shown");
  }

  /**
   * After the page changed under the pointer: the anchor may now say something else, or
   * be gone or hidden with its panel.
   */
  refresh() {
    const anchor = this.anchor;
    this.anchor = null;
    if (anchor?.isConnected && !anchor.closest("[hidden]")) this.show(anchor);
    else this.hide();
  }

  place(anchor) {
    const k = parseFloat(getComputedStyle(document.documentElement).getPropertyValue("--k"));
    const target = anchor.getBoundingClientRect();
    const box = this.element.getBoundingClientRect();
    const gap = GAP * k;
    const around = anchor.closest("[data-tip-side]");
    let left = target.left + (target.width - box.width) / 2;
    let top = target.top - gap - box.height;
    if (around?.dataset.tipSide === "corner") {
      left = target.right;
      top = target.top - box.height;
    } else if (around?.dataset.tipSide === "right") {
      left = around.getBoundingClientRect().right + gap;
      top = target.top + (target.height - box.height) / 2;
    } else if (top < 0) {
      top = target.bottom + gap;
    }
    this.element.style.left = `${Math.max(0, Math.min(left, innerWidth - box.width))}px`;
    this.element.style.top = `${Math.max(0, Math.min(top, innerHeight - box.height))}px`;
  }
}
