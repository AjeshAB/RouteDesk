import { expect, test } from "vitest";

import { raiseTicketAddress } from "./raise-ticket-address";

const LINK = {
  link_id: "l1",
  isp_name: "Example ISP",
  location_name: "Kochi",
} as const;

test("a link with a problem gets a subject that names it", () => {
  const address = raiseTicketAddress({ ...LINK, status: "down" });
  const query = new URLSearchParams(address.split("?")[1]);
  expect(address.startsWith("/operations/tickets/new?")).toBe(true);
  expect(query.get("link")).toBe("l1");
  expect(query.get("subject")).toBe("Link down: Example ISP at Kochi");
  expect(
    new URLSearchParams(
      raiseTicketAddress({ ...LINK, status: "weak" }).split("?")[1],
    ).get("subject"),
  ).toBe("Link weak: Example ISP at Kochi");
});

test("a link that works leaves the subject to the person", () => {
  const query = new URLSearchParams(
    raiseTicketAddress({ ...LINK, status: "up" }).split("?")[1],
  );
  expect(query.get("link")).toBe("l1");
  expect(query.has("subject")).toBe(false);
});
