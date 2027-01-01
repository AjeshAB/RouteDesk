import type { AnalyticsRange } from "@/lib/api/generated";

/** The times that figures can cover. */
export const RANGES: { value: AnalyticsRange; label: string }[] = [
  { value: "day", label: "24 hours" },
  { value: "week", label: "7 days" },
  { value: "month", label: "30 days" },
  { value: "quarter", label: "90 days" },
  { value: "year", label: "1 year" },
];

/** A year of every link at once would take too long to add up. */
export const REPORT_RANGES = RANGES.filter(({ value }) => value !== "year");
