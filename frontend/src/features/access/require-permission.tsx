import type { ReactNode } from "react";

import { Panel } from "@/components/ui/panel";
import { getCurrentUser } from "@/lib/auth/current-user.server";
import { can, canAny, type Permission } from "@/lib/auth/permissions";

/**
 * Shows a page only to people who hold `permission`, and an explanation to
 * others. With a list in `permission` they need every one of them, and with
 * `anyOf` a single one is enough.
 */
export async function RequirePermission({
  permission = [],
  anyOf,
  children,
}: {
  permission?: Permission | readonly Permission[];
  anyOf?: readonly Permission[];
  children: ReactNode;
}) {
  const user = await getCurrentUser();
  const needed = [permission].flat() as Permission[];
  const isAllowed =
    user &&
    needed.every((item) => can(user, item)) &&
    (!anyOf || canAny(user, anyOf));
  if (isAllowed) return children;
  return (
    <Panel title="You do not have access to this page">
      <p>Ask an administrator if you need it for your work.</p>
    </Panel>
  );
}
