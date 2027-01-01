import type { Metadata } from "next";

import { PageHeader } from "@/components/ui/page-header";
import { RequirePermission } from "@/features/access/require-permission";
import { TaxPanel } from "@/features/tax-categories/tax-panel";

export const metadata: Metadata = { title: "Tax rates" };

/** Tax categories and their rates. */
export default function TaxSettingsPage() {
  return (
    <RequirePermission permission="settings.view">
      <PageHeader
        title="Tax rates"
        description="What is added to invoices, and from which day on."
      />
      <TaxPanel />
    </RequirePermission>
  );
}
