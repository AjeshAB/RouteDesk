import type { Metadata } from "next";
import { redirect } from "next/navigation";

import { AuthCard } from "@/features/auth/auth-card";
import { TwoFactorSettings } from "@/features/two-factor/two-factor-settings";
import { getCurrentUser } from "@/lib/auth/current-user.server";

export const metadata: Metadata = { title: "Two-step sign-in" };

/** For setting up two-step sign-in, by choice or because a role needs it. */
export default async function TwoStepSignInPage() {
  const user = await getCurrentUser();
  if (!user) redirect("/login");
  if (user.must_change_password) redirect("/change-password");
  return (
    <AuthCard
      title="Two-step sign-in"
      description={
        user.must_set_up_two_factor
          ? "Your role needs a code from an app at every login. Set it up to continue."
          : "A code from an app on your phone, after your password."
      }
    >
      <TwoFactorSettings isRequired={user.must_set_up_two_factor} />
    </AuthCard>
  );
}
