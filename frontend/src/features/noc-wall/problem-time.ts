import { formatDuration } from "@/lib/format/duration";

/**
 * How long a link has had its problem, such as "Down for 2 h 5 min". Empty
 * where the start is not known.
 */
export function problemTime(
  label: string,
  since: string | null | undefined,
  now: number,
): string {
  if (!since) return label;
  const seconds = Math.max(0, (now - Date.parse(since)) / 1000);
  return `${label} for ${formatDuration(seconds)}`;
}
