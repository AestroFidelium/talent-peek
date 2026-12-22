// The hotkey frame (HeroAbilHotkeyFrame) at the right of a talent's row: the key of the
// ability the talent belongs to, or its kind.

/** The frame's look (its HotkeyAbility, HotkeyHeroic … states) by its label. */
const LOOKS = { "Heroic (R)": "heroic", R: "heroic", Active: "active", Passive: "passive" };

/** `label` (Q … Z, Heroic (R), Trait, Active, Passive) after the upgrade arrow or the quest mark. */
export function hotkeyFrame({ label, mark }) {
  const frame = document.createElement("span");
  frame.className = "hotkey";
  frame.dataset.look = LOOKS[label] ?? "ability";
  if (mark) frame.dataset.mark = mark;
  const text = document.createElement("span");
  text.className = "hotkey-label";
  text.textContent = label;
  frame.append(document.createElement("i"), text);
  return frame;
}
