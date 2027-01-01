import { describe, expect, it } from "vitest";

import type { ReportSchedule } from "@/lib/api/generated";

import { describeSchedule } from "./describe-schedule";

const at = (part: Partial<ReportSchedule>) =>
  describeSchedule({
    frequency: "daily",
    weekdays: [],
    month_day: 1,
    at: "09:00:00",
    ...part,
  });

describe("describeSchedule", () => {
  it("joins days in a row", () => {
    expect(at({ weekdays: [1, 2, 3, 4, 5, 6, 7] })).toBe("Every day at 09:00");
    expect(at({ weekdays: [1, 2, 3, 4, 5, 6] })).toBe(
      "Monday to Saturday at 09:00",
    );
  });

  it("lists other days", () => {
    expect(at({ weekdays: [1, 3, 5] })).toBe(
      "Every Monday, Wednesday, Friday at 09:00",
    );
    expect(at({ frequency: "weekly", weekdays: [1] })).toBe(
      "Every Monday at 09:00",
    );
  });

  it("names the day of the month", () => {
    expect(at({ frequency: "monthly", month_day: 5 })).toBe(
      "On day 5 of every month at 09:00",
    );
  });
});
