const checkTime = new Intl.DateTimeFormat("en-IN", {
  day: "numeric",
  month: "short",
  hour: "numeric",
  minute: "2-digit",
  second: "2-digit",
});

/** Formats the time of a check to the second: "1 Jan, 6:03:12 pm". */
export function formatCheckTime(value: string): string {
  return checkTime.format(new Date(value));
}
