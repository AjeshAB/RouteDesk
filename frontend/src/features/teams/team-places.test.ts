import { expect, test } from "vitest";

import { withPlace } from "./team-places";

test("a person has one position per team", () => {
  const joined = withPlace([], "a", "employee");
  expect(joined).toEqual([{ team_id: "a", position: "employee" }]);
  const both = withPlace(joined, "b", "lead");
  expect(withPlace(both, "a", "lead")).toEqual([
    { team_id: "b", position: "lead" },
    { team_id: "a", position: "lead" },
  ]);
});

test("choosing nothing takes the person out", () => {
  const places = withPlace([], "a", "lead");
  expect(withPlace(places, "a", "")).toEqual([]);
});
