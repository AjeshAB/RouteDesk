import type { Metadata } from "next";

import { ButtonLink } from "@/components/ui/button";
import { PageHeader } from "@/components/ui/page-header";
import { RequirePermission } from "@/features/access/require-permission";
import { EmailReportsPanel } from "@/features/email-reports/email-reports-panel";

export const metadata: Metadata = { title: "Email reports" };

/** The lists that go out by email every day, week or month. */
export default function EmailReportsPage() {
  return (
    <RequirePermission permission="alerts.view">
      <PageHeader
        title="Email reports"
        description="Lists that go out by themselves every day, week or month."
        actions={
          <ButtonLink href="/operations/settings">Back to settings</ButtonLink>
        }
      />
      <EmailReportsPanel />
    </RequirePermission>
  );
}
