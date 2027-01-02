import { TicketPlus } from "lucide-react";
import type { Metadata } from "next";

import { ButtonLink } from "@/components/ui/button";
import { PageHeader } from "@/components/ui/page-header";
import { RequirePermission } from "@/features/access/require-permission";
import { CustomerTicketList } from "@/features/customer-tickets/customer-ticket-list";
import { requirePortal } from "@/lib/auth/current-user.server";
import { can } from "@/lib/auth/permissions";

export const metadata: Metadata = { title: "Tickets" };

/** The customer's own tickets. The API leaves out everyone else's. */
export default async function CustomerTicketsPage() {
  const user = await requirePortal("customer");
  return (
    <RequirePermission permission="tickets.view">
      <PageHeader
        title="Tickets"
        description="Your requests, and our answers."
        actions={
          can(user, "tickets.create") && (
            <ButtonLink
              icon={TicketPlus}
              look="primary"
              href="/customer/tickets/new"
            >
              New ticket
            </ButtonLink>
          )
        }
      />
      <CustomerTicketList />
    </RequirePermission>
  );
}
