import type { Metadata } from "next";

import { ButtonLink } from "@/components/ui/button";
import { PageHeader } from "@/components/ui/page-header";
import { RequirePermission } from "@/features/access/require-permission";
import { MyAbsence } from "@/features/teams/my-absence";
import { TicketWorkspace } from "@/features/ticket-views/ticket-workspace";
import { requirePortal } from "@/lib/auth/current-user.server";
import { can } from "@/lib/auth/permissions";

export const metadata: Metadata = { title: "Tickets" };

/** Every ticket of every team. */
export default async function TicketsPage() {
  const user = await requirePortal("operations");
  return (
    <RequirePermission permission="tickets.view">
      <PageHeader
        title="Tickets"
        description="Requests and problems, and who works on them."
        actions={
          <>
            <MyAbsence />
            {can(user, "tickets.configure") && (
              <ButtonLink href="/operations/settings/tickets">
                Ticket settings
              </ButtonLink>
            )}
            {can(user, "tickets.create") && (
              <ButtonLink look="primary" href="/operations/tickets/new">
                New ticket
              </ButtonLink>
            )}
          </>
        }
      />
      <TicketWorkspace />
    </RequirePermission>
  );
}
