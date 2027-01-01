import { Badge } from "@/components/ui/badge";
import { ColourBadge } from "@/features/tickets/colour-badge";
import type { CustomerTicket } from "@/lib/api/generated";

/** Where a ticket stands, and whether staff wrote last. */
export function CustomerTicketStatus({ ticket }: { ticket: CustomerTicket }) {
  const isOpen = ticket.status_group !== "resolved";
  return (
    <span className="inline-flex flex-wrap gap-1.5">
      <ColourBadge colour={ticket.status_colour}>
        {ticket.status_name}
      </ColourBadge>
      {isOpen && ticket.is_answered && <Badge tone="good">Answered</Badge>}
    </span>
  );
}
