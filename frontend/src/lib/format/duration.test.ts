import { expect, test } from "vitest";

import { formatDuration } from "./duration";

test("keeps the two largest units", () => {
  expect(formatDuration(45)).toBe("45 s");
  expect(formatDuration(300)).toBe("5 min");
  expect(formatDuration(3600)).toBe("1 h");
  expect(formatDuration(7500)).toBe("2 h 5 min");
  expect(formatDuration(2 * 86_400 + 3 * 3600 + 600)).toBe("2 d 3 h");
});
