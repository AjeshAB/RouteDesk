import { expect, test } from "vitest";

import { formatFileSize } from "./file-size";

test("picks a readable unit", () => {
  expect(formatFileSize(10)).toBe("1 KB");
  expect(formatFileSize(348_160)).toBe("340 KB");
  expect(formatFileSize(2_516_582)).toBe("2.4 MB");
});
