import { expect, test } from "vitest";

import { describeEmails } from "./describe-emails";

test("says what became of each email", () => {
  expect(describeEmails({ sent: 0, waiting: 0, failed: 0 })).toBe("");
  expect(describeEmails({ sent: 2, waiting: 0, failed: 1 })).toBe(
    "Emailed to 2 people. The email to 1 person could not be sent.",
  );
  expect(describeEmails({ sent: 0, waiting: 1, failed: 0 })).toBe(
    "The email to 1 person is on its way.",
  );
});
