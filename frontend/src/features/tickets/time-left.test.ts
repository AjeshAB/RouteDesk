import { expect, test } from "vitest";

import { describeTimeLeft } from "./time-left";

const now = new Date("2027-01-01T10:00:00Z");

test("the time left is told in large units", () => {
  const left = (due: string) => describeTimeLeft(due, now);
  expect(left("2027-01-01T12:05:00Z")).toBe("2 h 5 min left");
  expect(left("2027-01-03T13:00:00Z")).toBe("2 d 3 h left");
  expect(left("2027-01-01T09:57:00Z")).toBe("Late by 3 min");
});

test("seconds do not matter", () => {
  expect(describeTimeLeft("2027-01-01T10:00:05Z", now)).toBe("1 min left");
});
