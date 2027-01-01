import { Badge } from "@/components/ui/badge";
import type { ProjectStatus } from "@/lib/api/generated";

/** Every status of a project and what it is called. */
export const PROJECT_STATUSES: { value: ProjectStatus; label: string }[] = [
  { value: "active", label: "Active" },
  { value: "on_hold", label: "On hold" },
  { value: "closed", label: "Closed" },
];

const TONES = { active: "good", on_hold: "warn", closed: "neutral" } as const;

/** Shows the status of a project. */
export function ProjectStatusBadge({ status }: { status: ProjectStatus }) {
  const label = PROJECT_STATUSES.find((item) => item.value === status)?.label;
  return <Badge tone={TONES[status]}>{label}</Badge>;
}
