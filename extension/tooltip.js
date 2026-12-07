// The game's tooltip (StandardTooltip.StormLayout): one element outside the panels that
// shows what the anchor under the pointer says, centred above it (the panel's buttons
// anchor theirs TopCenter) or below it when the screen has no room above, kept inside
// the screen. Inside an element with `data-tip-side="right"` (the talent panel) it
// stands right of that element instead, level with the anchor, so it covers none of the
// element's other anchors. It fades in and out (StandardTooltip's FadeTime, in the
// stylesheet).

/** Between an anchor and its tooltip, in layout units. */
const GAP = 8;

export class Tooltip {
  /**
   * `element` is the tooltip. `describe(anchor, element)` fills it with what `anchor`
   * says and returns whether it says anything.
   */
  constructor(element, describe) {
    this.element = element;
    this.describe = describe;
    this.anchor = null;
  }

  /** Shows what `anchor` says; hides the tooltip when it says nothing. */
  show(anchor) {
    if (anchor === this.anchor) return;
    if (!this.describe(anchor, this.element)) {
      this.hide();
      return;
    }
    this.anchor = anchor;
    this.place(anchor);
    this.element.classList.add("shown");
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
    const side = anchor.closest('[data-tip-side="right"]');
    if (side) {
      const middle = target.top + (target.height - box.height) / 2;
      const right = side.getBoundingClientRect().right;
      this.element.style.left = `${Math.min(right + gap, innerWidth - box.width)}px`;
      this.element.style.top = `${Math.max(0, Math.min(middle, innerHeight - box.height))}px`;
      return;
    }
    const centred = target.left + (target.width - box.width) / 2;
    const left = Math.max(0, Math.min(centred, innerWidth - box.width));
    const above = target.top - gap - box.height;
    const below = Math.min(target.bottom + gap, innerHeight - box.height);
    this.element.style.left = `${left}px`;
    this.element.style.top = `${above >= 0 ? above : Math.max(0, below)}px`;
  }
}
