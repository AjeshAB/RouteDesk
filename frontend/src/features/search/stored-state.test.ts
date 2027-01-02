import { expect, test } from "vitest";

import type { StateWord } from "./query-words";
import { storedState } from "./stored-state";

test("states go to the search in their stored form", () => {
  const states: [StateWord, string][] = [
    [{ type: "ticket_group", group: "open" }, "open"],
    [{ type: "stage", stage: "live" }, "live"],
    [{ type: "project_status", status: "on_hold" }, "on_hold"],
    [{ type: "location_status", status: "closed" }, "closed"],
  ];
  for (const [state, stored] of states) {
    expect(storedState(state)).toBe(stored);
  }
});

test("whether a link works is left to the NOC wall", () => {
  expect(storedState({ type: "monitoring", status: "down" })).toBeNull();
});
