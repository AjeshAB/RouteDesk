import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { CustomerTicketPage } from "@/features/customer-tickets/customer-ticket-page";

export const metadata: Metadata = { title: "Ticket" };

/** Opens one of the customer's own tickets. */
export default async function CustomerTicketDetailPage({
  params,
}: PageProps<"/customer/tickets/[id]">) {
  const { id } = await params;
  return (
    <RequirePermission permission="tickets.view">
      <CustomerTicketPage id={id} />
    </RequirePermission>
  );
}
