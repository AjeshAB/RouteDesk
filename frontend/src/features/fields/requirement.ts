import { STAGES } from "@/features/links/link-stage";
import type { RequiredFrom } from "@/lib/api/generated";

/** Every moment from which a link's detail can be required, in order. */
export const REQUIREMENTS: RequiredFrom[] = [
  "start",
  "feasibility",
  "ordered",
  "installation",
  "noc_check",
  "live",
];

/** Says from when a detail is required, such as "Required before Live". */
export function describeRequirement(from: RequiredFrom): string {
  return from === "start"
    ? "Required"
    : `Required before the stage “${STAGES[from].label}”`;
}
