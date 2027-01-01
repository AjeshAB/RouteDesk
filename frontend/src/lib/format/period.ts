import { formatDate } from "./date";

/** Formats the days from `start` to `end`, or a single day. */
export function formatPeriod(start: string, end: string): string {
  return start === end
    ? formatDate(start)
    : `${formatDate(start)} to ${formatDate(end)}`;
}
