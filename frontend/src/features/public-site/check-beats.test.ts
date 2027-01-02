import { describe, expect, it } from "vitest";

import { checkBeats } from "./check-beats";

describe("checkBeats", () => {
  it("reads the pattern twice over", () => {
    expect(checkBeats("uwd")).toEqual([
      "up",
      "weak",
      "down",
      "up",
      "weak",
      "down",
    ]);
  });

  it("counts an unknown letter as up", () => {
    expect(checkBeats("x")).toEqual(["up", "up"]);
  });
});
