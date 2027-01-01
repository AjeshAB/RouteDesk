import { expect, test } from "vitest";

import { describePromise, describeScope } from "./describe-target";

test("a target says which tickets it is for", () => {
  expect(describeScope({ project_name: "Acme", priority_name: "High" })).toBe(
    "Acme, High",
  );
  expect(describeScope({})).toBe("All other tickets");
});

test("a target says what it promises", () => {
  expect(
    describePromise({ first_reply_minutes: 30, resolution_minutes: 1620 }),
  ).toBe("First reply in 30 min, done in 27 h");
  expect(describePromise({ resolution_minutes: 90 })).toBe(
    "Done in 1 h 30 min",
  );
});
