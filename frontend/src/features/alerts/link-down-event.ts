/**
 * Name of the window event sent each time a toast says that links went down.
 * Anything else that should react, such as a sound, listens for it instead of
 * being built into the toasts:
 *
 * ```ts
 * window.addEventListener(LINKS_DOWN_EVENT, (event) => {
 *   const { count } = (event as CustomEvent<LinksDownDetail>).detail;
 * });
 * ```
 */
export const LINKS_DOWN_EVENT = "routedesk:links-down";

/** What the event carries. */
export interface LinksDownDetail {
  /** How many links went down at this look. */
  count: number;
  /** How many of their sites are left with no working link. */
  cutOff: number;
}

/** Tells the rest of the page that links went down. */
export function announceLinksDown(detail: LinksDownDetail) {
  window.dispatchEvent(
    new CustomEvent<LinksDownDetail>(LINKS_DOWN_EVENT, { detail }),
  );
}
