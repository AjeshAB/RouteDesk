import type { AlertCondition } from "@/lib/api/generated";

/** What each condition is called, and what it means. */
export const CONDITIONS: Record<
  AlertCondition,
  { label: string; hint?: string }
> = {
  checks: {
    label: "Checks in a row",
    hint: "How many bad checks it takes before people are told.",
  },
  minutes: {
    label: "Minutes",
    hint: "How long it lasts, or the time in which drops are counted.",
  },
  latency_ms: {
    label: "Slowest good answer (ms)",
    hint: "Leave empty to ignore latency.",
  },
  loss_percent: {
    label: "Most packet loss that is fine (%)",
    hint: "Leave empty to ignore packet loss.",
  },
  drops: { label: "Number of drops" },
  days_late: { label: "Days after the promised date" },
  days_before: {
    label: "Days before",
    hint: "One message for each. Put a comma between them, such as 30, 7.",
  },
  days_after: {
    label: "Days after",
    hint: "One message for each. Put a comma between them, such as 1, 7, 15.",
  },
};
