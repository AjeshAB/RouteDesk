import { TimeChart } from "@/components/ui/chart/time-chart";
import { Panel } from "@/components/ui/panel";
import type { Limits, LinkAnalytics } from "@/lib/api/generated";
import { formatLoss, formatMs } from "@/lib/format/measurements";

import { PointTable } from "./point-table";

/** Latency, packet loss and jitter over time, one below the other. */
export function AnalyticsCharts({
  analytics,
  limits,
}: {
  analytics: LinkAnalytics;
  limits?: Limits;
}) {
  const { points } = analytics;
  // Over hours there is always one slow answer, so the band would fill the chart.
  const hasBand = analytics.minutes_per_point < 30;
  const time = {
    from: Date.parse(analytics.from),
    to: Date.parse(analytics.to),
    step: analytics.minutes_per_point * 60_000,
  };
  const series = (pick: (point: (typeof points)[number]) => number | null) =>
    points.map((point) => ({ at: Date.parse(point.at), value: pick(point) }));
  const limit = (value: number | null | undefined) =>
    value == null ? undefined : { label: "Limit", value };
  return (
    <>
      <Panel
        title="Latency"
        description={
          hasBand
            ? "The line is the average. The band goes from the fastest to the slowest answer, and is cut off where it leaves the chart."
            : "Average of each part. Point at the line to see the fastest and the slowest answer."
        }
      >
        <TimeChart
          {...time}
          label="Latency over time"
          look="line"
          format={formatMs}
          limit={limit(limits?.latency_ms)}
          points={points.map((point) => ({
            at: Date.parse(point.at),
            value: point.avg_ms ?? null,
            range:
              hasBand && point.min_ms != null && point.max_ms != null
                ? [point.min_ms, point.max_ms]
                : undefined,
          }))}
          describe={(index) => {
            const point = points[index];
            return point?.avg_ms == null
              ? ""
              : `${formatMs(point.min_ms)} to ${formatMs(point.max_ms)}`;
          }}
        />
      </Panel>
      <div className="grid gap-4 xl:grid-cols-2">
        <Panel title="Packet loss">
          <TimeChart
            {...time}
            label="Packet loss over time"
            look="columns"
            format={formatLoss}
            maximum={100}
            limit={limit(limits?.loss_percent)}
            points={series((point) => point.loss_percent)}
          />
        </Panel>
        <Panel title="Jitter">
          <TimeChart
            {...time}
            label="Jitter over time"
            look="line"
            format={formatMs}
            points={series((point) => point.jitter_ms ?? null)}
          />
        </Panel>
      </div>
      <PointTable points={points} />
    </>
  );
}
