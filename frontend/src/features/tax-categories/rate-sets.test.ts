import { expect, test } from "vitest";

import type { TaxRate } from "@/lib/api/generated";

import { rateSetOn, rateSets } from "./rate-sets";

function igst(valid_from: string, rate_bp: number): TaxRate {
  return { valid_from, situation: "other_region", name: "IGST", rate_bp };
}

test("the newest set that has started applies", () => {
  const rates = [igst("2017-07-01", 1800), igst("2027-04-01", 1200)];
  expect(rateSets(rates).map((set) => set.validFrom)).toEqual([
    "2027-04-01",
    "2017-07-01",
  ]);
  expect(rateSetOn(rates, "2027-03-31")?.rates[0]?.rate_bp).toBe(1800);
  expect(rateSetOn(rates, "2027-04-01")?.rates[0]?.rate_bp).toBe(1200);
  expect(rateSetOn(rates, "2017-06-30")).toBeUndefined();
});
