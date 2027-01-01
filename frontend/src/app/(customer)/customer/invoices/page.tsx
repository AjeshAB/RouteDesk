import type { Metadata } from "next";

import { PageHeader } from "@/components/ui/page-header";
import { RequirePermission } from "@/features/access/require-permission";
import { InvoiceList } from "@/features/invoices/invoice-list";

export const metadata: Metadata = { title: "Invoices" };

/** The customer's own invoices. The API leaves out everyone else's. */
export default function CustomerInvoicesPage() {
  return (
    <RequirePermission permission="customer_invoices.view">
      <PageHeader
        title="Invoices"
        description="What you were asked to pay, and what you paid."
      />
      <InvoiceList />
    </RequirePermission>
  );
}
