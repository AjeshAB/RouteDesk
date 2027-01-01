"use client";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";

import { DashboardView } from "./dashboard-view";
import { useDashboard } from "./use-dashboard";
import { usePerformance } from "./use-performance";

/** The signed-in customer's dashboard. Refreshes by itself. */
export function CustomerDashboard() {
  const dashboard = useDashboard();
  const performance = usePerformance();
  return (
    <>
      <ErrorAlert error={dashboard.error} />
      {dashboard.isPending && <Loading />}
      {dashboard.data && (
        <DashboardView
          dashboard={dashboard.data}
          performance={performance.data}
          performanceError={performance.error}
        />
      )}
    </>
  );
}
