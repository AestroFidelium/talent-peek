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
 * The game's ColorAdjustMode Colorize: a texel's lightness maps black to black, mid-grey
 * to the dark colour and white to the light one; alpha is kept. (Fitted on the game's
 * screen: the team-side bar matches it, a plain dark-to-light map does not.)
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

/** A hidden SVG holding `filters`, for the page's body. */
export function filterSet(filters) {
  return svgElement("svg", { width: "0", height: "0", style: "position: absolute" }, filters);
}
