import { expect, test } from "vitest";

import { describeLimits } from "./describe-limits";

test("names only the limits that are set", () => {
  const limits = { down_after: 3, weak_after: 2 };
  expect(describeLimits(limits)).toBe("Down after 3 checks without an answer.");
  expect(describeLimits({ ...limits, latency_ms: 80, loss_percent: 5 })).toBe(
    "Down after 3 checks without an answer. Weak when answers take over 80 ms or 5% or more of the pings are lost in 2 checks in a row.",
  );
});
