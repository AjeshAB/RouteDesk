import { describe, expect, it } from "vitest";

import { problemTime } from "./problem-time";

describe("problemTime", () => {
  const now = Date.parse("2027-01-02T10:00:00Z");

  it("says how long the problem has lasted", () => {
    expect(problemTime("Down", "2027-01-02T07:55:00Z", now)).toBe(
      "Down for 2 h 5 min",
    );
  });

  it("does not go below nothing when clocks disagree", () => {
    expect(problemTime("Weak", "2027-01-02T10:00:30Z", now)).toBe(
      "Weak for 0 s",
    );
  });

  it("leaves out the time where the start is not known", () => {
    expect(problemTime("Down", null, now)).toBe("Down");
  });
});
