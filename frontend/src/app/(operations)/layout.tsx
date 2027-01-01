import type { ReactNode } from "react";

import { PortalShell } from "@/components/layout/portal-shell";
import { requirePortal } from "@/lib/auth/current-user.server";

/** Frame of the operations portal. Sends everyone else away. */
export default async function OperationsLayout({
  children,
}: {
  children: ReactNode;
}) {
  const user = await requirePortal("operations");
  return <PortalShell user={user}>{children}</PortalShell>;
}
