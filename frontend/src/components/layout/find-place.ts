import type { NavigationArea, NavigationItem } from "./navigation";

/** Where a page belongs in the menu. */
export interface Place {
  area: NavigationArea;
  item: NavigationItem;
}

/**
 * Finds the menu entry of a page. Pages below an entry, such as one link below
 * "Links", belong to it. The longest match wins, because the address of the
 * home page is the beginning of every other. Returns nothing for pages that are
 * only opened from elsewhere.
 */
export function findPlace(
  areas: NavigationArea[],
  pathname: string,
): Place | undefined {
  const home = areas[0]?.items[0]?.href;
  let best: Place | undefined;
  for (const area of areas) {
    for (const item of area.items) {
      const fits =
        pathname === item.href ||
        // Everything is below the home page, which says nothing.
        (item.href !== home && pathname.startsWith(`${item.href}/`));
      if (fits && item.href.length > (best?.item.href.length ?? 0)) {
        best = { area, item };
      }
    }
  }
  return best;
}
