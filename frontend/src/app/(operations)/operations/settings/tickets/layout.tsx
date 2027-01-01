import type { ReactNode } from "react";

import { RequirePermission } from "@/features/access/require-permission";

/** Lets only those who set up tickets see any page with settings for them. */
export default function TicketSettingsLayout({
  children,
}: {
  children: ReactNode;
}) {
  return (
    <RequirePermission permission="tickets.configure">
      {children}
    </RequirePermission>
  );
}
