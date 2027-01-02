import type { WallLink } from "@/lib/api/generated";

/** What changed between two looks at the wall. */
export interface DownChange {
  /** Links that are down now and were not at the last look. */
  newlyDown: WallLink[];
  /** Every link that is down now, to compare with at the next look. */
  downIds: string[];
}

/**
 * Finds the links that went down since the last look. With no last look, as on
 * the first page after signing in, nothing counts as new, so that links that
 * were already down do not all pop up at once.
 */
export function findNewlyDown(
  known: ReadonlySet<string> | null,
  links: WallLink[],
): DownChange {
  const down = links.filter((entry) => entry.link.status === "down");
  return {
    newlyDown: known
      ? down.filter((entry) => !known.has(entry.link.link_id))
      : [],
    downIds: down.map((entry) => entry.link.link_id),
  };
}
