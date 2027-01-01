import type { Metadata } from "next";

import { PageHeader } from "@/components/ui/page-header";
import { AccessSummary } from "@/features/access/access-summary";
import { OperationsDashboard } from "@/features/dashboard/operations-dashboard";
import { requirePortal } from "@/lib/auth/current-user.server";
import { can } from "@/lib/auth/permissions";

export const metadata: Metadata = { title: "Home" };

/**
 * First page of the operations portal: the ticket work that is waiting. People
 * who cannot see tickets get the list of what they can do instead.
 */
export default async function OperationsHomePage() {
  const user = await requirePortal("operations");
  const hasDashboard = can(user, "tickets.view");
  return (
    <>
      <PageHeader
        title={`Welcome, ${user.full_name}`}
        description={
          hasDashboard ? "Tickets that are not closed yet." : undefined
        }
      />
      {hasDashboard ? <OperationsDashboard /> : <AccessSummary />}
    </>
  );
}
