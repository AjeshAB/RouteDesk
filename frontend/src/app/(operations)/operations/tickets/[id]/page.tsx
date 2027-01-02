import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { TicketView } from "@/features/tickets/ticket-view";

export const metadata: Metadata = { title: "Ticket" };

/** Opens one ticket. */
export default async function TicketDetailPage({
  params,
}: PageProps<"/operations/tickets/[id]">) {
  const { id } = await params;
  return (
    <RequirePermission permission="tickets.view">
      <TicketView id={id} place="page" />
    </RequirePermission>
  );
}
