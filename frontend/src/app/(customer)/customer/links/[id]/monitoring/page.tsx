import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { LinkMonitoringPage } from "@/features/monitoring/link-monitoring-page";

export const metadata: Metadata = { title: "Uptime of a link" };

/** Uptime, outages and every ping of one of the customer's own links. */
export default async function LinkUptimePage({
  params,
}: PageProps<"/customer/links/[id]/monitoring">) {
  const { id } = await params;
  return (
    <RequirePermission permission={["links.view", "monitoring.view"]}>
      <LinkMonitoringPage id={id} />
    </RequirePermission>
  );
}
