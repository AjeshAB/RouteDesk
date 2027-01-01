import { expect, test } from "vitest";

import { formatDate } from "./date";

test("a calendar day stays the same day", () => {
  expect(formatDate("2027-01-01")).toBe("1 Jan 2027");
});
