// The game's keys for its panels: Tab (and F1, F2) opens and closes the scoreboard, Ctrl
// alone the streamer's talent panel, Escape closes everything. The page hears keys only
// while it has the focus, that is after the viewer clicked one of its zones or panels:
// keys pressed over the video go to Twitch's player.

/**
 * What each key asks for. Tab would move the focus and F1 open the browser's help, so
 * these keys are kept from the browser.
 */
const COMMANDS = {
  Tab: "scoreboard",
  F1: "scoreboard",
  F2: "scoreboard",
  Escape: "close",
};

/**
 * Calls `actions.scoreboard()`, `actions.talents()` or `actions.close()` as the keys
 * pressed on `target` ask. Ctrl counts only alone, pressed and let go with no other key
 * or click between, so Ctrl with another key stays the browser's shortcut.
 */
export function listenForKeys(target, actions) {
  let lone = false;
  target.addEventListener("keydown", (event) => {
    if (event.key === "Control") {
      if (!event.repeat) lone = true;
      return;
    }
    lone = false;
    if (event.ctrlKey || event.altKey || event.metaKey) return;
    const command = COMMANDS[event.key];
    if (!command) return;
    event.preventDefault();
    if (!event.repeat) actions[command]();
  });
  target.addEventListener("keyup", (event) => {
    if (event.key === "Control" && lone) actions.talents();
    lone = false;
  });
  target.addEventListener("pointerdown", () => {
    lone = false;
  });
}
