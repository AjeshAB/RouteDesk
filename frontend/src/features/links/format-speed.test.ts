import { expect, test } from "vitest";

import { formatSpeed } from "./format-speed";

test.each([
  [100, 50, "100 down, 50 up (Mbps)"],
  [100, null, "100 down (Mbps)"],
  [null, undefined, ""],
])("writes %s and %s as %j", (download, upload, text) => {
  expect(formatSpeed(download, upload)).toBe(text);
});
