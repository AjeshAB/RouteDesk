import { Badge } from "@/components/ui/badge";
import type { LinkGroup } from "@/lib/api/generated";

import { STATUS_ORDER, STATUSES } from "./statuses";

/** How many links of a group have each status, worst first. Leaves out zeros. */
export function StatusCounts({ group }: { group: LinkGroup }) {
  return (
    <span className="flex flex-wrap gap-1">
      {STATUS_ORDER.filter((status) => group[status] > 0).map((status) => (
        <Badge key={status} tone={STATUSES[status].tone}>
          {group[status]} {STATUSES[status].label.toLowerCase()}
        </Badge>
      ))}
    </span>
  );
}
