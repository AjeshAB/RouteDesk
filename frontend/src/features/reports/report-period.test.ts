import { describe, expect, it } from "vitest";

import { periodDays } from "./report-period";

describe("periodDays", () => {
  const today = "2027-03-01";

  it("counts today as one of the days", () => {
    expect(periodDays("7", today, {})).toEqual({
      from: "2027-02-23",
      to: today,
    });
  });

  it("starts the year in January", () => {
    expect(periodDays("year", today, {}).from).toBe("2027-01-01");
  });

  it("leaves days open that were not chosen", () => {
    expect(periodDays("custom", today, { from: "2027-01-05", to: "" })).toEqual(
      { from: "2027-01-05", to: undefined },
    );
    expect(periodDays("all", today, { from: "2027-01-05" })).toEqual({});
  });
});
