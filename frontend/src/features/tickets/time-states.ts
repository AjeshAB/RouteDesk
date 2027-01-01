import type { TimeState } from "@/lib/api/generated";

/** How a ticket stands against its time target. */
export const TIME_STATES: Record<
  TimeState,
  { label: string; tone: "neutral" | "warn" | "bad" }
> = {
  on_time: { label: "On time", tone: "neutral" },
  soon: { label: "Due soon", tone: "warn" },
  late: { label: "Late", tone: "bad" },
};
