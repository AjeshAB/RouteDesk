/**
 * Opens a page of ours with a full page load.
 *
 * Use it where a login starts, ends or changes. Unlike the router it throws
 * away everything in memory, so no data of the last person stays behind.
 */
export function loadPage(path: `/${string}`): void {
  window.location.assign(path);
}
