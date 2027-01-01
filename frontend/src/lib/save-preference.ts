const ONE_YEAR_IN_SECONDS = 365 * 24 * 60 * 60;

/**
 * Remembers how someone likes the screen, on this device. A cookie, so that the
 * server can draw the page that way from the start. Never for anything secret.
 */
export function savePreference(name: string, value: string) {
  document.cookie = `${name}=${encodeURIComponent(value)}; path=/; max-age=${ONE_YEAR_IN_SECONDS}; samesite=lax`;
}
