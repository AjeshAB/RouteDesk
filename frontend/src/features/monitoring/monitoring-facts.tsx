import { FactList } from "@/components/ui/fact-list";
import type { MonitoringDetails } from "@/lib/api/generated";
import { formatDateTime } from "@/lib/format/date-time";

import { describeLimits } from "./describe-limits";
import { StatusBadge } from "./status-badge";
import { whyUnmonitored } from "./why-unmonitored";

/** Where a link stands right now, and how that is decided. */
export function MonitoringFacts({
  monitoring,
}: {
  monitoring: MonitoringDetails;
}) {
  const reason = whyUnmonitored(monitoring);
  const status = reason ? "unmonitored" : (monitoring.status ?? "waiting");
  return (
    <>
      <FactList
        facts={[
          { label: "Status", value: <StatusBadge status={status} /> },
          {
            label: "Since",
            value:
              monitoring.status_since &&
              formatDateTime(monitoring.status_since),
          },
          { label: "Pinged address", value: monitoring.address },
          {
            label: "Last check",
            value:
              monitoring.last_checked_at &&
              formatDateTime(monitoring.last_checked_at),
          },
          {
            label: "Last answer",
            value:
              monitoring.last_checked_at &&
              formatDateTime(monitoring.last_replied_at),
          },
        ]}
      />
      <p className="text-ink-muted text-sm">
        {reason ?? describeLimits(monitoring.limits)}
      </p>
    </>
  );
}
