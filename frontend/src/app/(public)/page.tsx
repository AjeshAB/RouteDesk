import { redirect } from "next/navigation";

import { LandingPage } from "@/features/public-site/landing-page";
import { getCurrentUser } from "@/lib/auth/current-user.server";
import { homeFor } from "@/lib/auth/portal-home";

/**
 * The landing page for visitors. People who are signed in go straight to their
 * portal, as they always did.
 */
export default async function StartPage() {
  const user = await getCurrentUser();
  if (user) redirect(homeFor(user));
  return <LandingPage />;
}
