import { expect, test } from "vitest";

import { alertPath } from "./alert-path";

test("an alert leads to the closest record that it is about", () => {
  const ids = { project_id: "p", location_id: "l", link_id: "k" };
  expect(alertPath(ids)).toBe("/operations/links/k");
  expect(alertPath({ ...ids, invoice_id: "i" })).toBe("/operations/invoices/i");
  expect(alertPath({ ...ids, ticket_id: "t" })).toBe("/operations/tickets/t");
  expect(alertPath({ project_id: "p" })).toBe("/operations/projects/p");
});
