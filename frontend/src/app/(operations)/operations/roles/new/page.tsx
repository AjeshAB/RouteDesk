import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { RoleCreator } from "@/features/roles/role-editor";

export const metadata: Metadata = { title: "New role" };

/** Creates a role. `?copy=<id>` starts from an existing one. */
export default async function NewRolePage({
  searchParams,
}: PageProps<"/operations/roles/new">) {
  const { copy } = await searchParams;
  return (
    <RequirePermission permission="roles.create">
      <RoleCreator copyFromId={typeof copy === "string" ? copy : undefined} />
    </RequirePermission>
  );
}
