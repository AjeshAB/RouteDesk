import type { Metadata } from "next";

import { PageHeader } from "@/components/ui/page-header";
import { RequirePermission } from "@/features/access/require-permission";
import { LiveView } from "@/features/monitoring/live-view";

export const metadata: Metadata = { title: "Live monitoring" };

/** The customer's own links with their live status. */
export default function MonitoringPage() {
  return (
    <RequirePermission permission="monitoring.view">
      <PageHeader
        title="Live monitoring"
        description="Your links, pinged once a minute. Problems come first."
      />
      <LiveView />
    </RequirePermission>
  );
}
