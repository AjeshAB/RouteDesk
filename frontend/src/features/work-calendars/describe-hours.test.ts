import { expect, test } from "vitest";

import { describeHours } from "./describe-hours";

const day = (weekday: number, from = "09:00:00", to = "18:00:00") => ({
  weekday,
  from,
  to,
});

test("days with the same hours are told together", () => {
  const hours = [day(1), day(2), day(3, "10:00:00"), day(5), day(6)];
  expect(describeHours({ is_always: false, hours })).toBe(
    "Mon to Tue 09:00 to 18:00, Wed 10:00 to 18:00, Fri to Sat 09:00 to 18:00",
  );
});

test("a day can have a break", () => {
  const hours = [day(1, "09:00:00", "13:00:00"), day(1, "14:00:00")];
  expect(describeHours({ is_always: false, hours })).toBe(
    "Mon 09:00 to 13:00 and 14:00 to 18:00",
  );
});

test("day and night needs no hours", () => {
  expect(describeHours({ is_always: true })).toBe("Day and night, every day");
});
