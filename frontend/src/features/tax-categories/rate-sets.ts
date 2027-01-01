import type { TaxRate } from "@/lib/api/generated";

/** Rates that apply from a day on. */
export interface RateSet {
  validFrom: string;
  rates: TaxRate[];
}

/** Groups rates by the day they start, newest first. */
export function rateSets(rates: TaxRate[]): RateSet[] {
  const days = [...new Set(rates.map((rate) => rate.valid_from))];
  return days
    .sort()
    .reverse()
    .map((validFrom) => ({
      validFrom,
      rates: rates.filter((rate) => rate.valid_from === validFrom),
    }));
}

/** The rates that apply on a day, if there are any. */
export function rateSetOn(rates: TaxRate[], day: string): RateSet | undefined {
  return rateSets(rates).find((set) => set.validFrom <= day);
}
