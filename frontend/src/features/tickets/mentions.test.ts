import { expect, test } from "vitest";

import {
  completeMention,
  mentionBefore,
  mentionedIds,
  suggestPeople,
} from "./mentions";

const people = [
  { id: "1", full_name: "Anu" },
  { id: "2", full_name: "Anu Thomas" },
  { id: "3", full_name: "Rahul Menon" },
];

test("an @ at the start of a word begins a mention", () => {
  expect(mentionBefore("Hi @ra", 6)).toBe("ra");
  expect(mentionBefore("@", 1)).toBe("");
  expect(mentionBefore("Hi @ra, hello", 3)).toBeNull();
  expect(mentionBefore("write to a@b", 12)).toBeNull();
});

test("people are found by any part of their name", () => {
  const names = (typed: string) =>
    suggestPeople(people, typed).map((person) => person.full_name);
  expect(names("an")).toEqual(["Anu", "Anu Thomas"]);
  expect(names("men")).toEqual(["Rahul Menon"]);
  expect(names("Rahul Menon can")).toEqual([]);
});

test("the chosen name takes the place of what was typed", () => {
  expect(completeMention("Hi @ra please", 6, "Rahul Menon")).toEqual({
    text: "Hi @Rahul Menon please",
    caret: 16,
  });
});

test("only the person with the longest name that fits is meant", () => {
  expect(mentionedIds("@Anu Thomas please ask @Rahul Menon", people)).toEqual([
    "3",
    "2",
  ]);
  expect(mentionedIds("@Anu please", people)).toEqual(["1"]);
});
