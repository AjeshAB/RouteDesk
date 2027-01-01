import { expect, test } from "vitest";

import { niceTop, timeTicks } from "./scale";

test("rounds the top of an axis up", () => {
  expect(niceTop(0)).toBe(1);
  expect(niceTop(17)).toBe(20);
  expect(niceTop(31)).toBe(40);
  expect(niceTop(100)).toBe(100);
});

test("labels a handful of round times", () => {
  const from = new Date(2027, 0, 1, 9, 30).getTime();
  const day = timeTicks(from, from + 24 * 3_600_000);
  expect(new Date(day[0] ?? 0).getHours()).toBe(12);
  expect(day).toHaveLength(6);
  const month = timeTicks(from, from + 30 * 24 * 3_600_000);
  expect(month.every((tick) => new Date(tick).getHours() === 0)).toBe(true);
  expect(month.length).toBeLessThanOrEqual(7);
});
