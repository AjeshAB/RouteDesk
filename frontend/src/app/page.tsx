import { redirect } from "next/navigation";

import { getCurrentUser } from "@/lib/auth/current-user.server";
import { homeFor } from "@/lib/auth/portal-home";

/** Sends everyone to where they belong. The public landing page will go here. */
export default async function StartPage() {
  const user = await getCurrentUser();
  redirect(user ? homeFor(user) : "/login");
}
