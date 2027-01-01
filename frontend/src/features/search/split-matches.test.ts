import { expect, test } from "vitest";

import { splitMatches } from "./split-matches";

/** Shows matches in brackets. */
const marked = (text: string, search: string) =>
  splitMatches(text, search)
    .map((part) => (part.isMatch ? `[${part.text}]` : part.text))
    .join("");

test("every word is marked wherever it is, in any case", () => {
  expect(marked("Jio, Kochi, jio", "JIO kochi")).toBe("[Jio], [Kochi], [jio]");
  expect(marked("Kochi", "ko kochi")).toBe("[Kochi]");
  expect(marked("Kochi", " ")).toBe("Kochi");
});

test("signs with a meaning in patterns are ordinary text", () => {
  expect(marked("10.0.0.1 and 10x0", "10.0")).toBe("[10.0].0.1 and 10x0");
  expect(marked("a (b) [c]", "(b) [c]")).toBe("a [(b)] [[c]]");
});
