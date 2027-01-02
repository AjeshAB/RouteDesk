import { expect, test } from "vitest";

import type { CurrentUserResponse } from "@/lib/api/generated";

import { findPlace } from "./find-place";
import { navigationFor, pageName } from "./navigation";

const userWith = (permissions: string[]): CurrentUserResponse => ({
  id: "1",
  email: "asha@example.com",
  full_name: "Asha",
  portal: "operations",
  role_names: [],
  permissions,
  must_change_password: false,
  two_factor_enabled: false,
  must_set_up_two_factor: false,
});

const all = navigationFor(
  userWith([
    "tickets.view",
    "tickets.create",
    "tickets.configure",
    "projects.view",
    "locations.view",
    "links.view",
    "isps.view",
    "isp_payments.view",
    "settings.view",
  ]),
);
const at = (pathname: string, areas = all) => {
  const place = findPlace(areas, pathname);
  return place && pageName(place.area, place.item);
};

test("finds pages and what is below them", () => {
  expect(at("/operations")).toBe("Home / Overview");
  expect(at("/operations/projects/1")).toBe("Projects");
});

test("locations and links belong to projects", () => {
  expect(at("/operations/locations/1")).toBe("Projects");
  expect(at("/operations/links/1/monitoring")).toBe("Projects");
  const area = all.find(({ label }) => label === "Projects");
  expect(area?.items.map(({ label }) => label)).toEqual(["Projects"]);
});

test("people who cannot open projects keep their way to locations and links", () => {
  const some = navigationFor(userWith(["locations.view", "links.view"]));
  expect(at("/operations/locations/1", some)).toBe("Projects / Locations");
  expect(at("/operations/links/1", some)).toBe("Projects / Links");
});

test("the longest address wins", () => {
  expect(at("/operations/settings")).toBe("Settings / Company");
  expect(at("/operations/isps/1")).toBe("Settings / ISPs");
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

test("alerts open from the top bar and have no entry of their own", () => {
  expect(at("/operations/alerts")).toBe("Home / Overview");
  const home = all.find(({ label }) => label === "Home");
  expect(home?.items.map(({ label }) => label)).toEqual(["Overview"]);
});
