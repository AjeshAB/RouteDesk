import { expect, test } from "vitest";

import {
  completeSettings,
  isSameSettings,
  parseSettings,
} from "./view-settings";

const SETTINGS = completeSettings({
  layout: "list",
  query: { conditions: [{ field: "assignees", operator: "is_empty" }] },
});

test("the order of keys and empty parts make no difference", () => {
  const other = completeSettings({
    query: {
      search: "",
      conditions: [{ operator: "is_empty", values: [], field: "assignees" }],
    },
    columns: [],
    layout: "list",
  });
  expect(isSameSettings(SETTINGS, other)).toBe(true);
  expect(isSameSettings(SETTINGS, { ...other, group_by: "team" })).toBe(false);
});

test("settings survive the address, and nonsense is ignored", () => {
  expect(parseSettings(JSON.stringify(SETTINGS))).toEqual(SETTINGS);
  for (const text of [null, "", "{", "1", '{"query":{},"columns":3}']) {
    expect(parseSettings(text)).toBeNull();
  }
});
