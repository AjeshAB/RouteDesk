import { expect, test } from "vitest";

import { readQuery } from "./read-query";

test("plain words are searched as they are", () => {
  expect(readQuery("jio kochi", null)).toEqual({
    text: "jio kochi",
    kind: null,
    state: null,
    isPhrase: false,
  });
});

test("small words stay when nothing else was understood", () => {
  expect(readQuery("sign in", null).text).toBe("sign in");
});

test("down links in a city become down links searched by the city", () => {
  expect(readQuery("down links in Mysuru", null)).toEqual({
    text: "Mysuru",
    kind: "link",
    state: { type: "monitoring", status: "down" },
    isPhrase: true,
  });
});

test("open tickets of a customer", () => {
  expect(readQuery("open tickets Sahya Schools", null)).toEqual({
    text: "Sahya Schools",
    kind: "ticket",
    state: { type: "ticket_group", group: "open" },
    isPhrase: true,
  });
});

test("a word of a single kind brings its kind along", () => {
  const read = readQuery("planned in Kochi", null);
  expect(read.kind).toBe("location");
  expect(read.state).toEqual({ type: "location_status", status: "planned" });
  expect(read.text).toBe("Kochi");
});

test("a word of several kinds needs the kind", () => {
  expect(readQuery("closed", null).state).toBeNull();
  expect(readQuery("closed projects", null).state).toEqual({
    type: "project_status",
    status: "closed",
  });
  expect(readQuery("on hold projects", null).state).toEqual({
    type: "project_status",
    status: "on_hold",
  });
});

test("a chosen kind keeps the words of other kinds", () => {
  const read = readQuery("links jio", "ticket");
  expect(read.kind).toBe("ticket");
  expect(read.text).toBe("links jio");
});

test("a chosen kind understands its own words", () => {
  expect(readQuery("open jio", "ticket")).toEqual({
    text: "jio",
    kind: "ticket",
    state: { type: "ticket_group", group: "open" },
    isPhrase: true,
  });
});

test("words in quotes are searched for as they are", () => {
  const read = readQuery('"Live Wire" links', null);
  expect(read.kind).toBe("link");
  expect(read.state).toBeNull();
  expect(read.text).toBe("Live Wire");
});

test("a kind alone leaves nothing to search", () => {
  expect(readQuery("Tickets", null)).toEqual({
    text: "",
    kind: "ticket",
    state: null,
    isPhrase: true,
  });
});
