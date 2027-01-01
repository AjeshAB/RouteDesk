/** What a person can choose. "system" follows their device. */
export const THEMES = ["light", "system", "dark"] as const;

export type Theme = (typeof THEMES)[number];

/** Name of the cookie that keeps the choice. */
export const THEME_COOKIE = "theme";

/** Reads a stored choice. Anything unknown follows the device. */
export function parseTheme(value: string | undefined): Theme {
  return THEMES.find((theme) => theme === value) ?? "system";
}
