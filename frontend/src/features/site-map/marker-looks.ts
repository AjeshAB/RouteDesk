import type { MonitoringStatus } from "@/lib/api/generated";

interface MarkerLook {
  /** What it means for a site. */
  label: string;
  /** Sign inside, so that nothing depends on colour alone. */
  sign: string;
  className: string;
}

const QUIET = "bg-line-strong text-panel";

/** How a site looks on the map. */
export const MARKER_LOOKS: Record<MonitoringStatus, MarkerLook> = {
  down: {
    label: "Offline",
    sign: "×",
    className: "bg-bad-mark text-on-bad-mark",
  },
  weak: {
    label: "On backup or weak",
    sign: "!",
    className: "bg-warn-mark text-on-warn-mark",
  },
  up: {
    label: "Online",
    sign: "✓",
    className: "bg-good-mark text-on-good-mark",
  },
  waiting: { label: "Not checked yet", sign: "–", className: QUIET },
  unmonitored: { label: "Not monitored", sign: "–", className: QUIET },
};
