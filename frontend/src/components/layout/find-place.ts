import type { NavigationArea, NavigationItem } from "./navigation";

/** Where a page belongs in the menu. */
export interface Place {
  area: NavigationArea;
  item: NavigationItem;
}

/**
 * Finds the menu entry of a page. Pages below an entry, such as one project below
 * "Projects", belong to it, and so does what it lists in `alsoHolds`. The longest match wins, because the address of the
 * home page is the beginning of every other. Returns nothing for pages that are
 * only opened from elsewhere.
 */
export function findPlace(
  areas: NavigationArea[],
  pathname: string,
): Place | undefined {
  const home = areas[0]?.items[0]?.href;
  let best: Place | undefined;
  let longest = 0;
  for (const area of areas) {
    for (const item of area.items) {
      for (const href of [item.href, ...(item.alsoHolds ?? [])]) {
        const fits =
          pathname === href ||
          // Everything is below the home page, which says nothing.
          (href !== home && pathname.startsWith(`${href}/`));
        if (fits && href.length > longest) {
          best = { area, item };
          longest = href.length;
        }
      }
    }
  }
  return best;
}
