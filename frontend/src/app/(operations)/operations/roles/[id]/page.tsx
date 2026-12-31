import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { RoleEditor } from "@/features/roles/role-editor";

export const metadata: Metadata = { title: "Role" };

/** Opens one role. */
export default async function RolePage({
  params,
}: PageProps<"/operations/roles/[id]">) {
  const { id } = await params;
  return (
    <RequirePermission permission="roles.view">
      <RoleEditor id={id} />
    </RequirePermission>
  );
}
