import { Panel } from "@/components/ui/panel";
import type { LinkAnalytics, LinkStatus } from "@/lib/api/generated";
import { formatDateTime } from "@/lib/format/date-time";
import { formatDuration } from "@/lib/format/duration";

import { OutageTable } from "./outage-table";
import { STATUSES } from "./statuses";

const COLOURS: Record<LinkStatus, string> = {
  up: "bg-good-mark",
  weak: "bg-warn-mark",
  down: "bg-bad-mark",
};

/** When the link was up, weak or down, as one bar and as a list. */
export function AvailabilityPanel({ analytics }: { analytics: LinkAnalytics }) {
  const from = Date.parse(analytics.from);
  const length = Date.parse(analytics.to) - from;
  const share = (milliseconds: number) => (milliseconds / length) * 100;
  return (
    <Panel
      title="Availability"
      description="Empty parts were not monitored, and do not count."
    >
      <div>
        <div
          role="img"
          aria-label="When the link was up, weak or down. The table below lists the same."
          className="bg-well relative h-7 overflow-hidden rounded-lg"
        >
          {analytics.periods.map((period) => {
            const start = Math.max(0, Date.parse(period.started_at) - from);
            const end =
              Date.parse(period.started_at) + period.seconds * 1000 - from;
            return (
              <span
                key={`${period.started_at}:${period.status}`}
                title={`${STATUSES[period.status].label} from ${formatDateTime(period.started_at)}, for ${formatDuration(period.seconds)}`}
                className={`absolute inset-y-0 ${COLOURS[period.status]}`}
                style={{
                  left: `${share(start)}%`,
                  // A short outage has to stay visible in a long bar.
                  width: `max(${share(Math.max(0, end - start))}%, ${period.status === "up" ? 0 : 2}px)`,
                  zIndex: period.status === "down" ? 1 : undefined,
                }}
              />
            );
          })}
        </div>
        <div className="text-ink-muted mt-1 flex justify-between text-sm">
          <span>{formatDateTime(analytics.from)}</span>
          <span>Now</span>
        </div>
      </div>
      <ul className="flex flex-wrap gap-4 text-sm">
        {(["up", "weak", "down"] as const).map((status) => (
          <li key={status} className="flex items-center gap-2">
            <span
              aria-hidden
              className={`size-3 rounded-sm ${COLOURS[status]}`}
            />
            {STATUSES[status].label}
          </li>
        ))}
      </ul>
      <OutageTable periods={analytics.periods} />
    </Panel>
  );
}
