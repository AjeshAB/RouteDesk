import { expect, test } from "vitest";

import type { TicketStatus } from "@/lib/api/generated";

import { nextStatuses } from "./next-statuses";

const STATUSES = ["a", "b", "c", "off"].map((id) => ({
  id,
  name: id,
  is_active: id !== "off",
})) as TicketStatus[];

/** Ids of the statuses that can follow. */
function next(
  current: string,
  status_ids: string[] = [],
  moves: { from: string; to: string }[] = [],
) {
  return nextStatuses(STATUSES, { status_ids, moves }, current).map(
    (status) => status.id,
  );
}

test("everything in use can follow if the type sets no limits", () => {
  expect(next("a")).toEqual(["b", "c"]);
});

test("a type limits its statuses and the changes between them", () => {
  expect(next("a", ["a", "b"])).toEqual(["b"]);
  expect(next("a", [], [{ from: "a", to: "c" }])).toEqual(["c"]);
  expect(next("b", [], [{ from: "a", to: "c" }])).toEqual([]);
});

test("a ticket with a status its type does not use is never stuck", () => {
  expect(next("c", ["a", "b"], [{ from: "a", to: "b" }])).toEqual(["a", "b"]);
});
