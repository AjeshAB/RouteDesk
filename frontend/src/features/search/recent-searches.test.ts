import { expect, test } from "vitest";

import { MAX_RECENT, withRecent } from "./recent-searches";

test("the newest comes first, once", () => {
  expect(withRecent(["jio kochi", "TKT-1005"], " Jio Kochi ")).toEqual([
    "Jio Kochi",
    "TKT-1005",
  ]);
});

test("only the newest few are kept", () => {
  const many = Array.from({ length: MAX_RECENT }, (_, index) => `s${index}`);
  expect(withRecent(many, "new")).toHaveLength(MAX_RECENT);
  expect(withRecent(many, "new")[0]).toBe("new");
});

test("empty text changes nothing", () => {
  expect(withRecent(["a"], "  ")).toEqual(["a"]);
});
