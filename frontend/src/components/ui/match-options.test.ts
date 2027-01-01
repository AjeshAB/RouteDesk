import { expect, test } from "vitest";

import { matchOptions, nextByLetter } from "./match-options";

const OPTIONS = ["Any status", "Kerala", "Karnataka", "Tamil Nadu"].map(
  (label) => ({ value: label, label }),
);
const names = (search: string) =>
  matchOptions(OPTIONS, search).map(({ label }) => label);

test("finds entries by any of their words, in any case", () => {
  expect(names("KA")).toEqual(["Karnataka"]);
  expect(names("nadu tam")).toEqual(["Tamil Nadu"]);
  expect(names("zz")).toEqual([]);
});

test("lists everything while nothing is typed", () => {
  expect(names("  ")).toHaveLength(4);
});

test("a letter goes to the next entry that starts with it, and round again", () => {
  expect(nextByLetter(OPTIONS, "k", 0)).toBe(1);
  expect(nextByLetter(OPTIONS, "K", 1)).toBe(2);
  expect(nextByLetter(OPTIONS, "k", 2)).toBe(1);
  expect(nextByLetter(OPTIONS, "x", 2)).toBe(2);
});
