import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { InvoicePage } from "@/features/invoices/invoice-page";

export const metadata: Metadata = { title: "Invoice" };

/** Opens an invoice or credit note. */
export default async function OperationsInvoicePage({
  params,
}: PageProps<"/operations/invoices/[id]">) {
  const { id } = await params;
  return (
    <RequirePermission permission="customer_invoices.view">
      <InvoicePage id={id} />
    </RequirePermission>
  );
}
