import type { Metadata } from "next";

import { PageHeader } from "@/components/ui/page-header";
import { RequirePermission } from "@/features/access/require-permission";
import { NewTeamButton } from "@/features/teams/new-team-button";
import { TeamList } from "@/features/teams/team-list";
import { requirePortal } from "@/lib/auth/current-user.server";
import { can } from "@/lib/auth/permissions";

export const metadata: Metadata = { title: "Teams" };

/** Teams of staff. */
export default async function TeamsPage() {
  const user = await requirePortal("operations");
  return (
    <RequirePermission permission="teams.view">
      <PageHeader
        title="Teams"
        description="Each person in a team is a Lead or an Employee, and gets the access that comes with it."
        actions={can(user, "teams.create") && <NewTeamButton />}
      />
      <TeamList />
    </RequirePermission>
  );
}
