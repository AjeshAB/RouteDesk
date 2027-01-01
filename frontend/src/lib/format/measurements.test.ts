import { expect, test } from "vitest";

import { formatLoss, formatMs, formatUptime } from "./measurements";

test("writes latency with a decimal only where it matters", () => {
  expect(formatMs(8.44)).toBe("8.4 ms");
  expect(formatMs(119.6)).toBe("120 ms");
  expect(formatMs(9.97)).toBe("10 ms");
  expect(formatMs(0.03)).toBe("<0.1 ms");
  expect(formatMs(null)).toBe("–");
});

test("never hides a small loss or a short outage", () => {
  expect(formatLoss(0)).toBe("0%");
  expect(formatLoss(0.03)).toBe("<0.1%");
  expect(formatLoss(12.4)).toBe("12%");
  expect(formatUptime(99.9999)).toBe("99.99%");
  expect(formatUptime(99.95)).toBe("99.95%");
  expect(formatUptime(100)).toBe("100.00%");
});
