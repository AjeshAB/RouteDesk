import { Badge } from "@/components/ui/badge";
import type { MonitoringStatus } from "@/lib/api/generated";

import { STATUSES } from "./statuses";

/** Shows whether a link works. */
export function StatusBadge({ status }: { status: MonitoringStatus }) {
  return <Badge tone={STATUSES[status].tone}>{STATUSES[status].label}</Badge>;
}
