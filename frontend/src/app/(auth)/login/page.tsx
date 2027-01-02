import type { Metadata } from "next";
import Link from "next/link";
import { redirect } from "next/navigation";

import { AuthCard } from "@/features/auth/auth-card";
import { LoginForm } from "@/features/auth/login-form";
import { getCurrentUser } from "@/lib/auth/current-user.server";
import { homeFor } from "@/lib/auth/portal-home";

export const metadata: Metadata = { title: "Log in" };

/** The one login page for customers and staff. */
export default async function LoginPage() {
  const user = await getCurrentUser();
  if (user) redirect(homeFor(user));
  return (
    <AuthCard
      title="Log in"
      description="For customers and staff."
      footer={
        <>
          New to RouteDesk?{" "}
          <Link href="/contact" className="text-brand underline">
            Talk to us
          </Link>{" "}
          and we will set up your account.
        </>
      }
    >
      <LoginForm />
    </AuthCard>
  );
}
