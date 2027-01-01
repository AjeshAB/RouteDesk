import { Badge } from "@/components/ui/badge";
import type { Stage } from "@/lib/api/generated";

/** What each stage is called, and its colour. */
export const STAGES: Record<
  Stage,
  { label: string; tone: "neutral" | "info" | "good" | "warn" | "bad" }
> = {
  requested: { label: "Requested", tone: "info" },
  feasibility: { label: "Feasibility check", tone: "info" },
  ordered: { label: "Waiting for approval", tone: "warn" },
  installation: { label: "Installation", tone: "info" },
  noc_check: { label: "Network check", tone: "info" },
  live: { label: "Live", tone: "good" },
  blocked: { label: "Blocked", tone: "bad" },
  not_feasible: { label: "Not feasible", tone: "neutral" },
  terminated: { label: "Terminated", tone: "neutral" },
};

/** Stages on the way to a working link, in order. */
export const STAGES_TO_LIVE: Stage[] = [
  "requested",
  "feasibility",
  "ordered",
  "installation",
  "noc_check",
  "live",
];

/** Shows the stage of a link. */
export function StageBadge({ stage }: { stage: Stage }) {
  return <Badge tone={STAGES[stage].tone}>{STAGES[stage].label}</Badge>;
}
