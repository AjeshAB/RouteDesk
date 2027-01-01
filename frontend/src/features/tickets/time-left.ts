import { formatDuration } from "@/lib/format/duration";

/** Says how long there is until a time: "2 h 5 min left", "Late by 3 min". */
export function describeTimeLeft(due: string, now = new Date()): string {
  const seconds = (new Date(due).getTime() - now.getTime()) / 1000;
  const length = formatDuration(Math.max(60, Math.abs(seconds)));
  return seconds >= 0 ? `${length} left` : `Late by ${length}`;
}
