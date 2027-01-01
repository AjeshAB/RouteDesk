/** Rounds the top of an axis up to a number that is easy to read. */
export function niceTop(value: number): number {
  if (value <= 0) return 1;
  const size = 10 ** Math.floor(Math.log10(value));
  const step = [1, 2, 4, 5, 10].find((factor) => value <= factor * size);
  return (step ?? 10) * size;
}

const HOUR = 3_600_000;
const DAY = 24 * HOUR;

/** Times to label on an axis, on full hours or at midnight of the reader. */
export function timeTicks(from: number, to: number): number[] {
  const length = to - from;
  const isHourly = length <= 2 * DAY;
  const step = isHourly
    ? 4 * HOUR
    : Math.max(1, Math.ceil(length / DAY / 7)) * DAY;
  const start = new Date(from);
  start.setHours(0, 0, 0, 0);
  const ticks: number[] = [];
  // Steps by calendar, because a day can have 23 or 25 hours.
  for (let index = 0; ; index += 1) {
    const tick = new Date(start);
    if (isHourly) tick.setHours(start.getHours() + (index * step) / HOUR);
    else tick.setDate(start.getDate() + (index * step) / DAY);
    if (tick.getTime() > to) return ticks;
    if (tick.getTime() >= from) ticks.push(tick.getTime());
  }
}

const hour = new Intl.DateTimeFormat("en-IN", { hour: "numeric" });
const day = new Intl.DateTimeFormat("en-IN", {
  day: "numeric",
  month: "short",
});

/** Labels a tick with its hour, or with its day where the axis is longer. */
export function tickLabel(tick: number, from: number, to: number): string {
  const isMidnight = new Date(tick).getHours() === 0;
  const format = to - from <= 2 * DAY && !isMidnight ? hour : day;
  return format.format(tick);
}
