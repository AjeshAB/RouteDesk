"use client";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import type { AnalyticsRange, Limits } from "@/lib/api/generated";

import { AnalyticsCharts } from "./analytics-charts";
import { AnalyticsFigures } from "./analytics-figures";
import { AvailabilityPanel } from "./availability-panel";
import { HoursPanel } from "./hours-panel";
import { useLinkAnalytics } from "./use-link-analytics";

/** What can be looked at below the figures. */
export type AnalyticsPart = "availability" | "charts" | "hours";

/** The figures of a link for the chosen time, with one part of the rest. */
export function LinkAnalyticsView({
  linkId,
  range,
  limits,
  part,
}: {
  linkId: string;
  range: AnalyticsRange;
  limits: Limits;
  part: AnalyticsPart;
}) {
  const analytics = useLinkAnalytics(linkId, range);
  if (!analytics.data) {
    return analytics.error ? (
      <ErrorAlert error={analytics.error} />
    ) : (
      <Loading />
    );
  }
  if (analytics.data.totals.checks === 0) {
    return (
      <Panel>
        <p className="text-ink-muted py-8 text-center">
          There are no checks in this time.
        </p>
      </Panel>
    );
  }
  return (
    <div
      className={`flex flex-col gap-3 ${analytics.isPlaceholderData ? "opacity-60" : ""}`}
    >
      <ErrorAlert error={analytics.error} />
      <AnalyticsFigures analytics={analytics.data} />
      {part === "availability" && (
        <AvailabilityPanel analytics={analytics.data} />
      )}
      {part === "charts" && (
        <AnalyticsCharts analytics={analytics.data} limits={limits} />
      )}
      {part === "hours" && (
        <HoursPanel
          hours={analytics.data.hours}
          timeZone={analytics.data.time_zone}
        />
      )}
    </div>
  );
}
