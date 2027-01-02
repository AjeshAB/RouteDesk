import { expect, test } from "vitest";

import type { SearchHit, TicketStatus } from "@/lib/api/generated";

import { filterHits } from "./filter-hits";

const hit = (id: string, status: string): SearchHit => ({
  id,
  target: { page: "ticket", id },
  title: `Ticket ${id}`,
  status,
});

const status = (
  name: string,
  group: TicketStatus["group"],
  customer_name?: string,
) => ({ id: name, name, group, customer_name, colour: "grey" }) as TicketStatus;

test("links by stage", () => {
  const hits = [hit("a", "live"), hit("b", "blocked")];
  expect(filterHits(hits, { type: "stage", stage: "live" }, undefined)).toEqual(
    [hits[0]],
  );
});

test("tickets by the group of their status, also under customer names", () => {
  const statuses = [
    status("New", "open"),
    status("With ISP", "paused", "In progress"),
    status("Done", "resolved"),
  ];
  const hits = [hit("a", "New"), hit("b", "In progress"), hit("c", "Done")];
  expect(
    filterHits(hits, { type: "ticket_group", group: "open" }, statuses),
  ).toEqual([hits[0]]);
  expect(
    filterHits(hits, { type: "ticket_group", group: "paused" }, statuses),
  ).toEqual([hits[1]]);
});

test("without the statuses, tickets cannot be told apart", () => {
  expect(
    filterHits([], { type: "ticket_group", group: "open" }, undefined),
  ).toBeNull();
});
