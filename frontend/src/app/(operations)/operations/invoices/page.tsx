import type { Metadata } from "next";

import { PageHeader } from "@/components/ui/page-header";
import { RequirePermission } from "@/features/access/require-permission";
import { InvoiceList } from "@/features/invoices/invoice-list";

export const metadata: Metadata = { title: "Invoices" };

/** Invoices and credit notes of all customers. */
export default function OperationsInvoicesPage() {
  return (
    <RequirePermission permission="customer_invoices.view">
      <PageHeader
        title="Invoices"
        description="What customers were asked to pay, and what they paid."
      />
      <InvoiceList />
    </RequirePermission>
  );
}
