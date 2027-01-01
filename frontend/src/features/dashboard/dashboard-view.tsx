import type { ReactNode } from "react";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { SectionTabs } from "@/components/ui/section-tabs";
import { StoppedNotice } from "@/features/monitoring/stopped-notice";
import type {
  CustomerDashboard,
  CustomerPerformance,
} from "@/lib/api/generated";

import { AffectedSites } from "./affected-sites";
import { AllLinks } from "./all-links";
import { InsightsPanel } from "./insights-panel";
import { MapPanel } from "./map-panel";
import { NetworkTotals } from "./network-totals";
import { Rankings } from "./rankings";

interface DashboardViewProps {
  dashboard: CustomerDashboard;
  /** Missing while it loads, as it takes longer. */
  performance: CustomerPerformance | undefined;
  performanceError?: unknown;
  /** The newest tickets. Leave out for people who may not see any. */
  tickets?: ReactNode;
}

/** The dashboard, wherever its data comes from. */
export function DashboardView({
  dashboard,
  performance,
  performanceError,
  tickets,
}: DashboardViewProps) {
  const { sites, summary } = dashboard;
  return (
    <>
      <StoppedNotice summary={summary} />
      <NetworkTotals dashboard={dashboard} />
      <SectionTabs
        label="Parts of the dashboard"
        sections={[
          {
            key: "overview",
            label: "Overview",
            content: (
              <>
                <AffectedSites sites={sites} />
                <MapPanel sites={sites} />
              </>
            ),
          },
          {
            key: "performance",
            label: "Performance",
            content: (
              <>
                <ErrorAlert error={performanceError} />
                {!performance && !performanceError && <Loading />}
                {performance && (
                  <>
                    <Rankings sites={sites} performance={performance} />
                    <InsightsPanel
                      sites={sites}
                      insights={performance.insights}
                    />
                  </>
                )}
              </>
            ),
          },
          {
            key: "links",
            label: "All links",
            content: <AllLinks sites={sites} performance={performance} />,
          },
          {
            key: "tickets",
            label: "Recent tickets",
            isHidden: !tickets,
            content: tickets,
          },
        ]}
      />
    </>
  );
}
