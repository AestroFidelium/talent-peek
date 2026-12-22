// The game's colour effects as SVG filters, for CSS `filter: url(#…)`. Colour effects stay
// filters: a blend mode (mix- or background-blend-mode) inside a scaled panel makes
// Firefox draw the whole panel through a texture, which blurs its text.

const SVG = "http://www.w3.org/2000/svg";

export function svgElement(name, attributes = {}, children = []) {
  const element = document.createElementNS(SVG, name);
  for (const [key, value] of Object.entries(attributes)) element.setAttribute(key, value);
  element.append(...children);
  return element;
}

/**
 * The game's ColorAdjustMode Colorize on a grey texture: a texel's lightness maps black
 * to black, mid-grey to the dark colour and white to the light one; alpha is kept.
 * (Fitted on the game's screen: the team-side bar matches it, a plain dark-to-light map
 * does not.)
 */
export function colorize(id, dark, light) {
  const row = "0.299 0.587 0.114 0 0";
  const funcs = ["R", "G", "B"].map((channel, i) =>
    svgElement(`feFunc${channel}`, { type: "table", tableValues: `0 ${dark[i] / 255} ${light[i] / 255}` }),
  );
  return svgElement("filter", { id, "color-interpolation-filters": "sRGB" }, [
    svgElement("feColorMatrix", { values: `${row} ${row} ${row} 0 0 0 1 0` }),
    svgElement("feComponentTransfer", {}, funcs),
  ]);
}

/** The game's Color on an image: every texel multiplied by it. */
export function tint(id, [r, g, b]) {
  const values = `${r / 255} 0 0 0 0 0 ${g / 255} 0 0 0 0 0 ${b / 255} 0 0 0 0 0 1 0`;
  return svgElement("filter", { id, "color-interpolation-filters": "sRGB" }, [
    svgElement("feColorMatrix", { values }),
  ]);
}

/**
 * The parts of a filter that make `color` times each texel's strongest channel, opaque:
 * the lightest of the colour times each channel.
 */
function byStrongest(color) {
  const by = (channel) => {
    const row = (value) => [0, 1, 2].map((i) => (i === channel ? value / 255 : 0)).join(" ");
    const values = `${color.map((value) => `${row(value)} 0 0`).join(" ")} 0 0 0 0 1`;
    return svgElement("feColorMatrix", { in: "SourceGraphic", values, result: `by${channel}` });
  };
  return [
    ...[0, 1, 2].map(by),
    svgElement("feBlend", { in: "by0", in2: "by1", mode: "lighten", result: "by01" }),
    svgElement("feBlend", { in: "by01", in2: "by2", mode: "lighten" }),
  ];
}

/** The last part of a filter that made its image opaque: the source's alpha again. */
function sourceAlpha() {
  return svgElement("feComposite", { in2: "SourceGraphic", operator: "in" });
}

/**
 * The game's DesaturationColor, on what is disabled: that colour times the texel's
 * strongest channel. (Checked on the game's screen: the borders 434586 and 99416d turn
 * 574473 and 634d83 under a682dc.)
 */
export function desaturate(id, color) {
  return svgElement("filter", { id, "color-interpolation-filters": "sRGB" }, [
    ...byStrongest(color),
    sourceAlpha(),
  ]);
}

/**
 * The game's Colorize on a coloured texture, the hotkey frame's arrow: from black over
 * the colour to white, by 0.78 of the texel's strongest channel. (Fitted on three arrows
 * of the game's screen, to 3.5 of 255 on average.)
 */
export function recolor(id, color) {
  const funcs = ["R", "G", "B"].map((channel, i) =>
    svgElement(`feFunc${channel}`, { type: "table", tableValues: `0 ${color[i] / 255} 1` }),
  );
  return svgElement("filter", { id, "color-interpolation-filters": "sRGB" }, [
    ...byStrongest([199, 199, 199]),
    svgElement("feComponentTransfer", {}, funcs),
    sourceAlpha(),
  ]);
}

/** The game's Add of an even colour over an image: every texel plus that colour. */
export function add(id, color) {
  const [r, g, b] = color.map((channel) => channel / 255);
  const values = `1 0 0 0 ${r} 0 1 0 0 ${g} 0 0 1 0 ${b} 0 0 0 1 0`;
  return svgElement("filter", { id, "color-interpolation-filters": "sRGB" }, [
    svgElement("feColorMatrix", { values }),
  ]);
}

/** A hidden SVG holding `filters`, for the page's body. */
export function filterSet(filters) {
  return svgElement("svg", { width: "0", height: "0", style: "position: absolute" }, filters);
}
