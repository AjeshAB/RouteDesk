import { expect, test } from "vitest";

import type { Ticket, TicketField, TicketGroup } from "@/lib/api/generated";

import { boardColumns, withMove } from "./board-columns";

const TEAM = { key: "team", kind: "choice" } as TicketField;
const STATUS = { key: "status", kind: "choice" } as TicketField;
const CHOICES = [
  { value: "a", label: "A" },
  { value: "b", label: "B" },
  { value: "old", label: "Old (switched off)", isOld: true },
];
const TICKET = { id: "1" } as Ticket;

/** A group with one ticket. */
function group(value: string | null): TicketGroup {
  return { value, total: 1, tickets: [TICKET] };
}

test("columns without tickets are there, and old ones only with tickets", () => {
  const values = (field: TicketField, groups: TicketGroup[] = []) =>
    boardColumns(field, CHOICES, groups, []).map((column) => column.value);
  expect(values(STATUS)).toEqual(["a", "b"]);
  expect(values(STATUS, [group("old")])).toEqual(["a", "b", "old"]);
  expect(values(TEAM)).toEqual(["", "a", "b"]);
});

test("a chosen order comes first and the rest follows", () => {
  const columns = boardColumns(TEAM, CHOICES, [], ["b"]);
  expect(columns.map((column) => column.label)).toEqual(["B", "No team", "A"]);
});

test("a card moves at once", () => {
  const columns = boardColumns(STATUS, CHOICES, [group("a")], []);
  const moved = withMove(columns, { ticket: TICKET, from: "a", to: "b" });
  expect(moved.map((column) => column.total)).toEqual([0, 1]);
  expect(moved[1]?.tickets).toEqual([TICKET]);
  // The answer of the server may arrive before the move is forgotten.
  const late = boardColumns(STATUS, CHOICES, [group("b")], []);
  expect(
    withMove(late, { ticket: TICKET, from: "a", to: "b" }).map(
      (column) => column.total,
    ),
  ).toEqual([0, 1]);
});
