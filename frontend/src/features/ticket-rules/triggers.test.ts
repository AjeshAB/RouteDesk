import { expect, test } from "vitest";

import { describeTrigger } from "./triggers";

test("a rule says when it acts", () => {
  expect(describeTrigger({ trigger: "late" })).toBe("A time target is missed");
  expect(describeTrigger({ trigger: "silent", after_hours: 24 })).toBe(
    "Nothing happens for 24 hours",
  );
  expect(describeTrigger({ trigger: "changed", changed_fields: [] })).toBe(
    "A ticket changes",
  );
  expect(
    describeTrigger({
      trigger: "changed",
      changed_fields: ["team", "status"],
    }),
  ).toBe("A ticket changes: status, team");
});
