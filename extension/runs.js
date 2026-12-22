// A text of the generated modules (talents.js, abilities.js, vehicles.js) as nodes: runs of
// coloured text, numbers that grow with the hero's level or a vehicle's upgrades, and the
// quest icon.

/** The texts' quest icon, @UI/StormTalentInTextQuestIcon. */
const QUEST_ICON = "img/ui/storm_ui_ingame_talentpanel_upgrade_quest_icon.png";

/** `value` with at most `digits` decimals, halves away from zero, as the game rounds. */
function rounded(value, digits) {
  const scale = 10 ** digits;
  return (Math.sign(value) * Math.round(Math.abs(value) * scale)) / scale;
}

/**
 * A growing number as a hero of `level` reads it, and its growth: `376 (+4% per level)`.
 * The data holds the number of level 0, and the game counts the growth in 1/4096
 * (`Growing::at` in the hots-data crate). The game shows the number alone.
 */
function growing({ value, per_level: growth, digits = 0 }, level) {
  const factor = 1 + Math.round(growth * 4096) / 4096;
  // The growth stays on one line.
  return `${rounded(value * factor ** level, digits)} (+${rounded(growth * 100, 2)}%\u00a0per\u00a0level)`;
}

/** A vehicle's growing number after `upgrades` of them. */
function upgraded({ value, per_upgrade: step, digits = 0 }, upgrades) {
  return String(rounded(value + step * upgrades, digits));
}

/**
 * A text's runs as nodes, its numbers those of a hero of `level`, or of a vehicle upgraded
 * `level` times.
 */
export function describe(runs, level) {
  return runs.map((run) => {
    if (run.icon === "quest") {
      const icon = document.createElement("img");
      icon.src = QUEST_ICON;
      icon.alt = "";
      return icon;
    }
    const text = run.text ?? ("per_upgrade" in run ? upgraded(run, level) : growing(run, level));
    return run.color ? coloured(text, run.color) : document.createTextNode(text);
  });
}

/** Text in a colour of six hex digits. */
export function coloured(text, color) {
  const span = document.createElement("span");
  span.style.color = `#${color}`;
  span.textContent = text;
  return span;
}
