import { expect, test } from "vitest";

import type { CurrentUserResponse } from "@/lib/api/generated";

import { findPlace } from "./find-place";
import { navigationFor } from "./navigation";

const userWith = (permissions: string[]): CurrentUserResponse => ({
  id: "1",
  email: "asha@example.com",
  full_name: "Asha",
  portal: "operations",
  role_names: [],
  permissions,
  must_change_password: false,
});

const all = navigationFor(
  userWith([
    "tickets.view",
    "tickets.create",
    "tickets.configure",
    "links.view",
    "isps.view",
    "isp_payments.view",
    "settings.view",
  ]),
);
const at = (pathname: string, areas = all) => {
  const place = findPlace(areas, pathname);
  return place && `${place.area.label} / ${place.item.label}`;
};

test("finds pages and what is below them", () => {
  expect(at("/operations")).toBe("Home / Overview");
  expect(at("/operations/links")).toBe("Network / Links");
  expect(at("/operations/links/1/monitoring")).toBe("Network / Links");
});

test("the longest address wins", () => {
  expect(at("/operations/settings")).toBe("Settings / Company");
  expect(at("/operations/settings/fields")).toBe("Settings / Form fields");
  expect(at("/operations/settings/tickets/rules")).toBe("Settings / Rules");
  expect(at("/operations/tickets/new")).toBe("Tickets / New ticket");
  expect(at("/operations/tickets/1")).toBe("Tickets / All tickets");
});

test("similar addresses are not mixed up", () => {
  expect(at("/operations/isp-payments/1")).toBe("Finance / ISP payments");
});

test("a page that is not in the person's menu has no place", () => {
  const few = navigationFor(userWith(["tickets.view"]));
  expect(few.map(({ label }) => label)).toEqual(["Home", "Tickets"]);
  expect(at("/operations/links/1", few)).toBeUndefined();
});
