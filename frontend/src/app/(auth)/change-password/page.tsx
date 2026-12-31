import type { Metadata } from "next";
import { redirect } from "next/navigation";

import { AuthCard } from "@/features/auth/auth-card";
import { ChangePasswordForm } from "@/features/auth/change-password-form";
import { getCurrentUser } from "@/lib/auth/current-user.server";

export const metadata: Metadata = { title: "Change password" };

/** For changing one's own password, by choice or after a temporary one. */
export default async function ChangePasswordPage() {
  const user = await getCurrentUser();
  if (!user) redirect("/login");
  return (
    <AuthCard
      title="Change password"
      description={
        user.must_change_password
          ? "You logged in with a temporary password. Choose your own to continue."
          : "Your other devices will be logged out."
      }
    >
      <ChangePasswordForm isRequired={user.must_change_password} />
    </AuthCard>
  );
}
