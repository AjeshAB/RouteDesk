import { Plus } from "lucide-react";
import type { Metadata } from "next";

import { ButtonLink } from "@/components/ui/button";
import { PageHeader } from "@/components/ui/page-header";
import { SectionTabs } from "@/components/ui/section-tabs";
import { RequirePermission } from "@/features/access/require-permission";
import { RoleSetList } from "@/features/role-sets/role-set-list";
import { RoleList } from "@/features/roles/role-list";
import { TwoFactorRoles } from "@/features/roles/two-factor-roles";
import { requirePortal } from "@/lib/auth/current-user.server";
import { can } from "@/lib/auth/permissions";

export const metadata: Metadata = { title: "Roles" };

/** Roles, role sets, and the roles that need two-step sign-in. */
export default async function RolesPage() {
  const user = await requirePortal("operations");
  return (
    <RequirePermission permission="roles.view">
      <PageHeader
        title="Roles"
        description="A role decides what people can do in each module."
        actions={
          can(user, "roles.create") && (
            <ButtonLink icon={Plus} look="primary" href="/operations/roles/new">
              New role
            </ButtonLink>
          )
        }
      />
      <SectionTabs
        label="Show"
        sections={[
          { key: "roles", label: "Roles", content: <RoleList /> },
          { key: "sets", label: "Role sets", content: <RoleSetList /> },
          {
            key: "two-step",
            label: "Two-step sign-in",
            content: <TwoFactorRoles />,
          },
        ]}
      />
    </RequirePermission>
  );
}
