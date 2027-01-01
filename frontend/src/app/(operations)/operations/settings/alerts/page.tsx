import type { Metadata } from "next";

import { PageHeader } from "@/components/ui/page-header";
import { RequirePermission } from "@/features/access/require-permission";
import { AlertRulesPanel } from "@/features/alerts/alert-rules-panel";

export const metadata: Metadata = { title: "Alert rules" };

/** Who in the company is told about what. */
export default function AlertSettingsPage() {
  return (
    <RequirePermission permission="alerts.view">
      <PageHeader
        title="Alert rules"
        description="Who is told about what, when and how."
      />
      <AlertRulesPanel owner={{ kind: "company" }} />
    </RequirePermission>
  );
}
