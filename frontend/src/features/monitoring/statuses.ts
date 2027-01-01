import type { MonitoringStatus } from "@/lib/api/generated";

/** What each status is called, its colours, and what it means. */
export const STATUSES: Record<
  MonitoringStatus,
  {
    label: string;
    tone: "neutral" | "good" | "warn" | "bad";
    meaning: string;
  }
> = {
  down: { label: "Down", tone: "bad", meaning: "No answer" },
  weak: { label: "Weak", tone: "warn", meaning: "Slow or losing packets" },
  up: { label: "Up", tone: "good", meaning: "Working" },
  waiting: {
    label: "Waiting",
    tone: "neutral",
    meaning: "Not checked yet",
  },
  unmonitored: {
    label: "Unmonitored",
    tone: "neutral",
    meaning: "Not live, no static IP, or switched off",
  },
};

/** Every status, worst first. */
export const STATUS_ORDER: MonitoringStatus[] = [
  "down",
  "weak",
  "up",
  "waiting",
  "unmonitored",
];
