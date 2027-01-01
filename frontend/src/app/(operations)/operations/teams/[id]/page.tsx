import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { TeamPage } from "@/features/teams/team-page";

export const metadata: Metadata = { title: "Team" };

/** Opens one team. */
export default async function TeamDetailPage({
  params,
}: PageProps<"/operations/teams/[id]">) {
  const { id } = await params;
  return (
    <RequirePermission permission="teams.view">
      <TeamPage id={id} />
    </RequirePermission>
  );
}
