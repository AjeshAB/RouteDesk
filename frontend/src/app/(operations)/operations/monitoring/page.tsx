import type { Metadata } from "next";

import { PageHeader } from "@/components/ui/page-header";
import { RequirePermission } from "@/features/access/require-permission";
import { LiveView } from "@/features/monitoring/live-view";

export const metadata: Metadata = { title: "Live monitoring" };

/** All links with their live status. */
export default function MonitoringPage() {
  return (
    <RequirePermission permission="monitoring.view">
      <PageHeader
        title="Live monitoring"
        description="Every link, pinged once a minute. Problems come first."
      />
      <LiveView />
    </RequirePermission>
  );
}
