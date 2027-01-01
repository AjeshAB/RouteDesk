import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { InvoicePage } from "@/features/invoices/invoice-page";

export const metadata: Metadata = { title: "Invoice" };

/** Opens one of the customer's own invoices. */
export default async function CustomerInvoicePage({
  params,
}: PageProps<"/customer/invoices/[id]">) {
  const { id } = await params;
  return (
    <RequirePermission permission="customer_invoices.view">
      <InvoicePage id={id} />
    </RequirePermission>
  );
}
