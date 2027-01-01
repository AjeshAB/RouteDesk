import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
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
}

/** The dashboard, wherever its data comes from. */
export function DashboardView({
  dashboard,
  performance,
  performanceError,
}: DashboardViewProps) {
  const { sites, summary } = dashboard;
  return (
    <>
      <StoppedNotice summary={summary} />
      <NetworkTotals dashboard={dashboard} />
      <MapPanel sites={sites} />
      <AffectedSites sites={sites} />
      <ErrorAlert error={performanceError} />
      {!performance && !performanceError && <Loading />}
      {performance && (
        <>
          <InsightsPanel sites={sites} insights={performance.insights} />
          <Rankings sites={sites} performance={performance} />
        </>
      )}
      <AllLinks sites={sites} performance={performance} />
    </>
  );
}
