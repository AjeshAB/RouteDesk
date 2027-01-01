import { expect, test } from "vitest";

import { describeCycle, describePricePeriod } from "./describe-cycle";

test("cycles read like a sentence", () => {
  const quarterly = {
    unit: "month",
    price_every: 1,
    bill_every: 3,
    timing: "advance",
  } as const;
  expect(describePricePeriod(quarterly)).toBe("per month");
  expect(describeCycle(quarterly)).toBe("Every 3 months, in advance");
  const yearly = { ...quarterly, price_every: 12, bill_every: 12 };
  expect(describePricePeriod(yearly)).toBe("per year");
  expect(describeCycle({ ...yearly, timing: "arrears" })).toBe(
    "Every year, afterwards",
  );
  expect(describeCycle({ ...quarterly, unit: "once" })).toBe("Once");
});
