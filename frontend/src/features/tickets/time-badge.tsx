import { Badge } from "@/components/ui/badge";
import type { TicketTimes } from "@/lib/api/generated";

import { describeTimeLeft } from "./time-left";
import { TIME_STATES } from "./time-states";

/** The time left until the next target. Empty while the clock stands still. */
export function TimeBadge({ times }: { times: TicketTimes }) {
  if (!times.state || !times.next_due_at) return null;
  return (
    <Badge tone={TIME_STATES[times.state].tone}>
      {describeTimeLeft(times.next_due_at)}
    </Badge>
  );
}
