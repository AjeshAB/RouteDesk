import { expect, test } from "vitest";

import type { TicketField } from "@/lib/api/generated";

import { completeConditions, startCondition } from "./operators";

const STATUS = { key: "status", kind: "choice" } as TicketField;
const CREATED = { key: "created_at", kind: "date" } as TicketField;
const FIELDS = [STATUS, CREATED];

test("a filter counts once it has its values", () => {
  const started = FIELDS.map(startCondition);
  expect(completeConditions(started, FIELDS)).toEqual([]);

  const between = { ...startCondition(CREATED), operator: "between" as const };
  const half = { ...between, values: ["2027-01-01", ""] };
  const whole = { ...between, values: ["2027-01-01", "2027-01-31"] };
  const empty = { ...startCondition(STATUS), operator: "is_empty" as const };
  const all = [half, whole, empty];
  expect(completeConditions(all, FIELDS)).toEqual([whole, empty]);
});

test("a filter for a field that is hidden now still counts", () => {
  const old = { field: "details.old", operator: "is_yes" as const, values: [] };
  expect(completeConditions([old], FIELDS)).toEqual([old]);
});
