import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { UserCreator } from "@/features/users/user-creator";

export const metadata: Metadata = { title: "New user" };

/** Adds a user. */
export default function NewUserPage() {
  return (
    <RequirePermission permission="users.create">
      <UserCreator />
    </RequirePermission>
  );
}
