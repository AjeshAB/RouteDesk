import type { Metadata } from "next";

import { PageHeader } from "@/components/ui/page-header";
import { RequirePermission } from "@/features/access/require-permission";
import { SellersPanel } from "@/features/sellers/sellers-panel";

export const metadata: Metadata = { title: "Company settings" };

/** The companies that send invoices. */
export default function CompanySettingsPage() {
  return (
    <RequirePermission permission="settings.view">
      <PageHeader title="Company" description="Who your invoices come from." />
      <SellersPanel />
    </RequirePermission>
  );
}
