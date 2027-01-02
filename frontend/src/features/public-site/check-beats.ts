/** How one ping check went, as the small bars of a link show it. */
export type CheckState = "up" | "weak" | "down";

const STATES: Record<string, CheckState> = { u: "up", w: "weak", d: "down" };

/**
 * Turns a pattern such as `"uuwd"` into checks, twice over, so that a strip
 * that slides by half its width starts again without a jump.
 */
export function checkBeats(pattern: string): CheckState[] {
  const once = [...pattern].map((letter) => STATES[letter] ?? "up");
  return [...once, ...once];
}

/** The colour of the bar of a check. */
export const BEAT_LOOK: Record<CheckState, string> = {
  up: "bg-good-mark",
  weak: "bg-warn-mark",
  down: "bg-bad-mark",
};
