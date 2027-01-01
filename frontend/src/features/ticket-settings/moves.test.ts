import { expect, test } from "vitest";

import { everyMove, withTargets } from "./moves";

test("starts with every change except to itself", () => {
  expect(everyMove(["a", "b"])).toEqual([
    { from: "a", to: "b" },
    { from: "b", to: "a" },
  ]);
});

test("replaces only what follows one status", () => {
  const moves = withTargets(everyMove(["a", "b", "c"]), "a", ["c"]);
  expect(moves.filter((move) => move.from === "a")).toEqual([
    { from: "a", to: "c" },
  ]);
  expect(moves).toHaveLength(5);
});
