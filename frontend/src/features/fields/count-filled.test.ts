import { expect, test } from "vitest";

import type { Field } from "@/lib/api/generated";

import { countFilled } from "./count-filled";

const field = (key: string): Field => ({
  key,
  label: key,
  type: "text",
  unit: "",
  options: [],
  is_internal: false,
});

test("no and zero count as filled in, empty text does not", () => {
  const fields = ["a", "b", "c", "d"].map(field);
  expect(countFilled(fields, { a: false, b: 0, c: "", other: "x" })).toBe(2);
});
