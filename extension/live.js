// The match as the streamer's machine sends it: talent-peek publishes each snapshot
// (crates/hots-live/src/snapshot.rs) to the channel's broadcast topic over Twitch's
// Extension PubSub, and the helper hands it to every viewer's page.

/**
 * Calls `received(snapshot)` with each snapshot the channel broadcasts. Returns false,
 * and calls nothing, outside Twitch (no helper on the page).
 */
export function listenForSnapshots(received) {
  const ext = window.Twitch?.ext;
  if (!ext) return false;
  ext.listen("broadcast", (_target, _contentType, message) => {
    let snapshot;
    try {
      snapshot = JSON.parse(message);
    } catch {
      return; // Not ours: the topic carries nothing else, but a page never breaks on it.
    }
    if (snapshot && typeof snapshot === "object" && Array.isArray(snapshot.p ?? [])) {
      received(snapshot);
    }
  });
  return true;
}
