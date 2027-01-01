import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { TicketPage } from "@/features/tickets/ticket-page";

export const metadata: Metadata = { title: "Ticket" };

/** Opens one ticket. */
export default async function TicketDetailPage({
  params,
}: PageProps<"/operations/tickets/[id]">) {
  const { id } = await params;
  return (
    <RequirePermission permission="tickets.view">
      <TicketPage id={id} />
    </RequirePermission>
  );
}
