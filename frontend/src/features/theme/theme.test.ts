import { expect, test } from "vitest";

import { parseTheme } from "./theme";

test("keeps a theme that was chosen", () => {
  expect(parseTheme("dark")).toBe("dark");
  expect(parseTheme("light")).toBe("light");
});

test("follows the device without a valid choice", () => {
  expect(parseTheme(undefined)).toBe("system");
  expect(parseTheme("sepia")).toBe("system");
});
