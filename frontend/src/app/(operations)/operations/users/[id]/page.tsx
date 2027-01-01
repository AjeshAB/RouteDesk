import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { UserEditor } from "@/features/users/user-editor";

export const metadata: Metadata = { title: "User" };

/** Opens one user. */
export default async function UserPage({
  params,
}: PageProps<"/operations/users/[id]">) {
  const { id } = await params;
  return (
    <RequirePermission permission="users.view">
      <UserEditor id={id} />
    </RequirePermission>
  );
}
