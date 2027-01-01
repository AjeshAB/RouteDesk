/** The times that a report can cover. */
export const PERIODS = [
  { value: "7", label: "7 days" },
  { value: "30", label: "30 days" },
  { value: "90", label: "90 days" },
  { value: "year", label: "This year" },
  { value: "all", label: "All time" },
  { value: "custom", label: "Choose days" },
] as const;

/** One of `PERIODS`. */
export type Period = (typeof PERIODS)[number]["value"];

/** First and last day, or nothing for no limit. */
export interface Days {
  from?: string;
  to?: string;
}

/**
 * The days of a period that ends on `today`, such as "2027-01-31". Today counts
 * as one of them, so 7 days start six days ago.
 */
export function periodDays(period: Period, today: string, chosen: Days): Days {
  switch (period) {
    case "all":
      return {};
    case "custom":
      return { from: chosen.from || undefined, to: chosen.to || undefined };
    case "year":
      return { from: `${today.slice(0, 4)}-01-01`, to: today };
    default: {
      const first = new Date(`${today}T00:00:00Z`);
      first.setUTCDate(first.getUTCDate() - Number(period) + 1);
      return { from: first.toISOString().slice(0, 10), to: today };
    }
  }
}
