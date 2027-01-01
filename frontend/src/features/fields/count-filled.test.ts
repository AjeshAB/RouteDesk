import { expect, test } from "vitest";

import type { RecordField } from "@/lib/api/generated";

import { countFilled } from "./count-filled";

const field = (key: string): RecordField => ({
  key,
  label: key,
  type: "text",
  unit: "",
  options: [],
  is_internal: false,
  rule: { is_shown: true },
});

test("no and zero count as filled in, empty text does not", () => {
  const fields = ["a", "b", "c", "d"].map(field);
  expect(countFilled(fields, { a: false, b: 0, c: "", other: "x" })).toBe(2);
});
