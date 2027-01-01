import { expect, test } from "vitest";

import type { DashboardSite } from "@/lib/api/generated";

import { findSites } from "./find-sites";

const SITES = [
  { name: "Head office", city: "Kochi", address: "MG Road", status: "up" },
  { name: "Branch", city: "Pune", address: "MG Road", status: "down" },
] as DashboardSite[];

test("finds every word in any part of a site, problems first", () => {
  const names = (search: string) =>
    findSites(SITES, search).map((site) => site.name);
  expect(names("")).toEqual(["Branch", "Head office"]);
  expect(names("mg kochi")).toEqual(["Head office"]);
  expect(names("PUNE")).toEqual(["Branch"]);
  expect(names("delhi")).toEqual([]);
});
