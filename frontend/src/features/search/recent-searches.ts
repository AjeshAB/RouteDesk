/** Where the recent searches are kept, in this browser only. */
const KEY = "routedesk-recent-searches";

/** How many are kept. */
export const MAX_RECENT = 6;

/** Puts `text` first, once, and keeps the newest few. */
export function withRecent(list: string[], text: string): string[] {
  const clean = text.trim();
  if (!clean) return list;
  const rest = list.filter(
    (item) => item.toLowerCase() !== clean.toLowerCase(),
  );
  return [clean, ...rest].slice(0, MAX_RECENT);
}

/** The searches that were opened lately, newest first. */
export function loadRecent(): string[] {
  try {
    const stored: unknown = JSON.parse(localStorage.getItem(KEY) ?? "[]");
    return Array.isArray(stored)
      ? stored.filter((item) => typeof item === "string").slice(0, MAX_RECENT)
      : [];
  } catch {
    // Private windows can refuse storage. Then there is nothing to show.
    return [];
  }
}

/** Keeps `list` for the next search. */
export function saveRecent(list: string[]): void {
  try {
    localStorage.setItem(KEY, JSON.stringify(list));
  } catch {
    // Nothing is lost but the convenience.
  }
}
