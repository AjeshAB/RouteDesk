import type { Metadata } from "next";

import { PageHeader } from "@/components/ui/page-header";
import { AccessSummary } from "@/features/access/access-summary";
import { CustomerDashboard } from "@/features/dashboard/customer-dashboard";
import { CustomerRecentTickets } from "@/features/dashboard/customer-recent-tickets";
import { DASHBOARD_PERMISSIONS } from "@/features/dashboard/permissions";
import { requirePortal } from "@/lib/auth/current-user.server";
import { can } from "@/lib/auth/permissions";

export const metadata: Metadata = { title: "Home" };

/** First page of the customer portal: how all of the customer's links are doing. */
export default async function CustomerHomePage() {
  const user = await requirePortal("customer");
  const hasDashboard = DASHBOARD_PERMISSIONS.every((item) => can(user, item));
  return (
    <>
      <PageHeader
        title={`Welcome, ${user.full_name}`}
        description={
          hasDashboard ? "Your locations and links right now." : undefined
        }
      />
      {hasDashboard ? <CustomerDashboard /> : <AccessSummary />}
      {/* The dashboard has the tickets in one of its parts. */}
      {!hasDashboard && can(user, "tickets.view") && <CustomerRecentTickets />}
    </>
  );
}
