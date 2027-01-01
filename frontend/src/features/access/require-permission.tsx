import type { ReactNode } from "react";

import { Panel } from "@/components/ui/panel";
import { getCurrentUser } from "@/lib/auth/current-user.server";
import { can, type Permission } from "@/lib/auth/permissions";

/**
 * Shows a page only to people who hold `permission`, and an explanation to
 * others. With a list, they need every one of them.
 */
export async function RequirePermission({
  permission,
  children,
}: {
  permission: Permission | readonly Permission[];
  children: ReactNode;
}) {
  const user = await getCurrentUser();
  const needed = [permission].flat() as Permission[];
  if (user && needed.every((item) => can(user, item))) return children;
  return (
    <Panel title="You do not have access to this page">
      <p>Ask an administrator if you need it for your work.</p>
    </Panel>
  );
}
