import { expect, test } from "vitest";

import { describeCounts } from "./describe-counts";

test("leaves out what is not added", () => {
  expect(describeCounts({ locations: 2, links: 1 })).toBe(
    "2 locations and 1 link",
  );
  expect(describeCounts({ locations: 0, links: 3 })).toBe("3 links");
  expect(describeCounts({ locations: 0, links: 0 })).toBe("nothing");
});
