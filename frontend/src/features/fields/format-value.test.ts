import { expect, test } from "vitest";

import { formatValue } from "./format-value";

test.each([
  ["yes_no", "", false, "No"],
  ["date", "", "2027-01-01", "1 Jan 2027"],
  ["number", "ms", 0, "0 ms"],
  ["text", "", undefined, ""],
] as const)("a %s with unit %j writes %j as %j", (type, unit, value, text) => {
  expect(formatValue({ type, unit }, value)).toBe(text);
});
