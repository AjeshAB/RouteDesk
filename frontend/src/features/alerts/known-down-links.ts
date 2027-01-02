/** Where this tab keeps the links that were down at its last look. */
const KEY = "routedesk:down-links";

/**
 * The links that were down at this tab's last look, or nothing before its
 * first. Kept for the tab, so that a reload still brings a toast about a link
 * that went down meanwhile, and a new tab does not bring one for every link
 * that was already down.
 */
export function readKnownDownLinks(): Set<string> | null {
  try {
    const saved = window.sessionStorage.getItem(KEY);
    return saved ? new Set(JSON.parse(saved) as string[]) : null;
  } catch {
    // Storage can be switched off, or hold something unreadable.
    return null;
  }
}

/** Remembers the links that are down now, for the next look. */
export function saveKnownDownLinks(ids: string[]) {
  try {
    window.sessionStorage.setItem(KEY, JSON.stringify(ids));
  } catch {
    // Without storage, a reload only starts afresh.
  }
}
