import { Badge } from "@/components/ui/badge";
import { StageBadge } from "@/features/links/link-stage";
import { LocationStatusBadge } from "@/features/locations/location-status";
import { ProjectStatusBadge } from "@/features/projects/project-status";
import type {
  LocationStatus,
  ProjectStatus,
  SearchKind,
  Stage,
} from "@/lib/api/generated";

/** What the stored statuses of other kinds are called. */
const NAMES: Record<string, string> = {
  draft: "Draft",
  credit_note: "Credit note",
  inactive: "Not in use",
  price: "Price",
  cost: "ISP cost",
  waived: "Nothing to pay",
  rejected: "Rejected",
};

/** Where a match stands. Each kind has statuses of its own. */
export function HitStatus({
  kind,
  status,
}: {
  kind: SearchKind;
  status: string;
}) {
  switch (kind) {
    case "project":
      return <ProjectStatusBadge status={status as ProjectStatus} />;
    case "location":
      return <LocationStatusBadge status={status as LocationStatus} />;
    case "link":
      return <StageBadge stage={status as Stage} />;
    case "ticket":
      // People name these themselves.
      return <Badge>{status}</Badge>;
    default:
      return <Badge>{NAMES[status] ?? status}</Badge>;
  }
}
