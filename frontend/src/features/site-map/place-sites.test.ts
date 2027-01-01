import { expect, test } from "vitest";

import type { DashboardSite } from "@/lib/api/generated";

import { toCity } from "./cities";
import { placeSites } from "./place-sites";

const CITIES = [
  toCity([["Aurangabad"], "IN", "Maharashtra", [19.9, 75.3], 6]),
  toCity([["Aurangabad"], "IN", "Bihar", [24.8, 84.4], 7]),
  toCity([["Dehra Dun", "Dehradun"], "IN", "Uttarakhand", [30.3, 78], 7]),
];

function place(site: Partial<DashboardSite>) {
  const full = { country_code: "IN", ...site } as DashboardSite;
  return placeSites([full], CITIES).map(({ at, isApproximate }) => ({
    at,
    isApproximate,
  }))[0];
}

test("uses the position of the site before that of its city", () => {
  expect(place({ latitude: 0, longitude: 76.2, city: "Aurangabad" })).toEqual({
    at: [0, 76.2],
    isApproximate: false,
  });
});

test("finds cities by any of their names, in the right state", () => {
  expect(place({ city: " DEHRADUN " })?.at).toEqual([30.3, 78]);
  expect(place({ city: "Aurangabad" })?.at).toEqual([19.9, 75.3]);
  expect(place({ city: "Aurangabad", region_name: "Bihar" })).toEqual({
    at: [24.8, 84.4],
    isApproximate: true,
  });
});

test("does not guess", () => {
  expect(place({ city: "Aurangabad", region_name: "Kerala" })).toBeUndefined();
  expect(place({ city: "Aurangabad", country_code: "DE" })).toBeUndefined();
  expect(place({ city: "Somewhere" })).toBeUndefined();
  expect(place({})).toBeUndefined();
});
