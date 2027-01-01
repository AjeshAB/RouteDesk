import { Badge } from "@/components/ui/badge";
import type { LocationStatus } from "@/lib/api/generated";

/** Every status of a location and what it is called. */
export const LOCATION_STATUSES: { value: LocationStatus; label: string }[] = [
  { value: "planned", label: "Planned" },
  { value: "active", label: "Active" },
  { value: "closed", label: "Closed" },
];

const TONES = { planned: "brand", active: "good", closed: "neutral" } as const;

/** Shows the status of a location. */
export function LocationStatusBadge({ status }: { status: LocationStatus }) {
  const label = LOCATION_STATUSES.find((item) => item.value === status)?.label;
  return <Badge tone={TONES[status]}>{label}</Badge>;
}
