import type { Metadata } from "next";

import { PageHeader } from "@/components/ui/page-header";
import { AccessSummary } from "@/features/access/access-summary";
import { requirePortal } from "@/lib/auth/current-user.server";

export const metadata: Metadata = { title: "Home" };

/** First page of the customer portal. The dashboard will go here. */
export default async function CustomerHomePage() {
  const user = await requirePortal("customer");
  return (
    <>
      <PageHeader title={`Welcome, ${user.full_name}`} />
      <AccessSummary />
    </>
  );
}
