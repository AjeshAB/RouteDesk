import type { ReactNode } from "react";

import { ButtonLink } from "@/components/ui/button";
import { PageHeader } from "@/components/ui/page-header";
import { RequirePermission } from "@/features/access/require-permission";
import { SettingsTabs } from "@/features/ticket-settings/settings-tabs";
import { requirePortal } from "@/lib/auth/current-user.server";
import { can } from "@/lib/auth/permissions";

/** The frame around every page with settings for tickets. */
export default async function TicketSettingsLayout({
  children,
}: {
  children: ReactNode;
}) {
  const user = await requirePortal("operations");
  return (
    <RequirePermission permission="tickets.configure">
      <PageHeader
        title="Ticket settings"
        description="How tickets look, how soon they have to be done, and what happens by itself."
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
      <SettingsTabs />
      {children}
    </RequirePermission>
  );
}
