import type { Metadata } from "next";

import { ButtonLink } from "@/components/ui/button";
import { PageHeader } from "@/components/ui/page-header";
import { RequirePermission } from "@/features/access/require-permission";
import { TicketSettings } from "@/features/ticket-settings/ticket-settings";
import { requirePortal } from "@/lib/auth/current-user.server";
import { can } from "@/lib/auth/permissions";

export const metadata: Metadata = { title: "Ticket settings" };

/** Statuses, types, priorities and everything else that shapes tickets. */
export default async function TicketSettingsPage() {
  const user = await requirePortal("operations");
  return (
    <RequirePermission permission="tickets.configure">
      <PageHeader
        title="Ticket settings"
        description="Your own statuses, types and priorities. Entries in use are switched off, not deleted."
        actions={
          <>
            {can(user, "settings.view") && (
              <ButtonLink href="/operations/settings/fields">
                Form fields
              </ButtonLink>
            )}
            <ButtonLink href="/operations/tickets">Tickets</ButtonLink>
          </>
        }
      />
      <TicketSettings />
    </RequirePermission>
  );
}
