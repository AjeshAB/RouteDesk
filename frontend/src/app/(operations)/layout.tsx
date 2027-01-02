import { Suspense, type ReactNode } from "react";

import { PortalShell } from "@/components/layout/portal-shell";
import { TicketPeek } from "@/features/tickets/ticket-peek";
import { requirePortal } from "@/lib/auth/current-user.server";

/** Frame of the operations portal. Sends everyone else away. */
export default async function OperationsLayout({
  children,
}: {
  children: ReactNode;
}) {
  const user = await requirePortal("operations");
  return (
    <PortalShell user={user}>
      {children}
      {/* A ticket opened from a list lies over whichever page holds it. */}
      <Suspense>
        <TicketPeek />
      </Suspense>
    </PortalShell>
  );
}
