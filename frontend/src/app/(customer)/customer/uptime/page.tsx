import type { Metadata } from "next";

import { PageHeader } from "@/components/ui/page-header";
import { RequirePermission } from "@/features/access/require-permission";
import { UptimeReport } from "@/features/monitoring/uptime-report";

export const metadata: Metadata = { title: "Uptime report" };

/** Compares the customer's own links over a time. */
export default function UptimePage() {
  return (
    <RequirePermission permission="monitoring.view">
      <PageHeader
        title="Uptime report"
        description="Your links with uptime, outages, latency and packet loss."
      />
      <UptimeReport />
    </RequirePermission>
  );
}
