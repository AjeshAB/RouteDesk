import type { Metadata } from "next";

import { RequirePermission } from "@/features/access/require-permission";
import { TicketCreator } from "@/features/tickets/ticket-creator";

export const metadata: Metadata = { title: "New ticket" };

/** Raises a ticket. */
export default function NewTicketPage() {
  return (
    <RequirePermission permission="tickets.create">
      <TicketCreator />
    </RequirePermission>
  );
}
