/**
 * Writes working time in hours and minutes: "27 h", "1 h 30 min". Not in days,
 * because a working day is shorter than a day.
 */
export function formatSpan(minutes: number): string {
  const parts = [
    minutes >= 60 && `${Math.floor(minutes / 60)} h`,
    minutes % 60 > 0 && `${minutes % 60} min`,
  ];
  return parts.filter(Boolean).join(" ") || "0 min";
}
