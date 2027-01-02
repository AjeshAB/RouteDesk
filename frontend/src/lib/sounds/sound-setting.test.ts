import { expect, test } from "vitest";

import { parseSoundSetting } from "./sound-setting";

test("keeps a choice that was made", () => {
  expect(parseSoundSetting("on", true)).toBe(true);
  expect(parseSoundSetting("off", false)).toBe(false);
});

test("starts with sounds on, unless the device asks for less motion", () => {
  expect(parseSoundSetting(null, false)).toBe(true);
  expect(parseSoundSetting(null, true)).toBe(false);
  expect(parseSoundSetting("loud", false)).toBe(true);
});
