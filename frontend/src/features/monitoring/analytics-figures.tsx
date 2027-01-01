import { Panel } from "@/components/ui/panel";
import { StatTile } from "@/components/ui/stat-tile";
import type { LinkAnalytics } from "@/lib/api/generated";
import { formatDuration } from "@/lib/format/duration";
import { formatLoss, formatMs, formatUptime } from "@/lib/format/measurements";

/** The figures of a link for the chosen time. */
export function AnalyticsFigures({ analytics }: { analytics: LinkAnalytics }) {
  const { totals, promised_uptime_percent: promised } = analytics;
  const isKept =
    promised != null && totals.uptime_percent != null
      ? totals.uptime_percent >= promised
      : null;
  return (
    <Panel title="Summary">
      <dl className="grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
        <StatTile
          label="Uptime"
          value={formatUptime(totals.uptime_percent)}
          note={
            isKept === null
              ? `of ${formatDuration(totals.monitored_seconds)} monitored`
              : `${isKept ? "Meets" : "Below"} the promised ${promised}%`
          }
        />
        <StatTile
          label="Outages"
          value={totals.outages}
          note={
            totals.outages > 0
              ? `${formatDuration(totals.down_seconds)} down, longest ${formatDuration(totals.longest_outage_seconds)}`
              : "Never down"
          }
        />
        <StatTile
          label="Average latency"
          value={formatMs(totals.avg_ms)}
          note={
            analytics.p95_ms != null
              ? `95% of checks below ${formatMs(analytics.p95_ms)}`
              : undefined
          }
        />
        <StatTile
          label="Packet loss"
          value={formatLoss(totals.loss_percent)}
          note={`${(totals.sent - totals.received).toLocaleString("en-IN")} of ${totals.sent.toLocaleString("en-IN")} pings`}
        />
        <StatTile
          label="Jitter"
          value={formatMs(totals.jitter_ms)}
          note="Average change between two answers"
        />
        <StatTile
          label="Fastest to slowest"
          value={`${formatMs(totals.min_ms)} to ${formatMs(totals.max_ms)}`}
          note="Of every single ping"
        />
        <StatTile
          label="Time weak"
          value={
            totals.weak_seconds > 0 ? formatDuration(totals.weak_seconds) : "0"
          }
          note="Slow or losing packets"
        />
        <StatTile
          label="Checks without an answer"
          value={totals.failed_checks.toLocaleString("en-IN")}
          note={`of ${totals.checks.toLocaleString("en-IN")} checks`}
        />
      </dl>
    </Panel>
  );
}
