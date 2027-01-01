import type { ReactNode } from "react";

import { PortalShell } from "@/components/layout/portal-shell";
import { requirePortal } from "@/lib/auth/current-user.server";

/** Frame of the customer portal. Sends everyone else away. */
export default async function CustomerLayout({
  children,
}: {
  children: ReactNode;
}) {
  const user = await requirePortal("customer");
  return <PortalShell user={user}>{children}</PortalShell>;
}
