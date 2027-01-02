import { UserPlus } from "lucide-react";
import type { Metadata } from "next";

import { ButtonLink } from "@/components/ui/button";
import { PageHeader } from "@/components/ui/page-header";
import { RequirePermission } from "@/features/access/require-permission";
import { UserList } from "@/features/users/user-list";
import { requirePortal } from "@/lib/auth/current-user.server";
import { can } from "@/lib/auth/permissions";

export const metadata: Metadata = { title: "Users" };

/** Everyone who can log in. */
export default async function UsersPage() {
  const user = await requirePortal("operations");
  return (
    <RequirePermission permission="users.view">
      <PageHeader
        title="Users"
        description="Everyone who can log in to RouteDesk."
        actions={
          can(user, "users.create") && (
            <ButtonLink
              icon={UserPlus}
              look="primary"
              href="/operations/users/new"
            >
              New user
            </ButtonLink>
          )
        }
      />
      <UserList />
    </RequirePermission>
  );
}
