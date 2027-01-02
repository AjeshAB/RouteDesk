"use client";

import { TicketPlus } from "lucide-react";

import { Badge } from "@/components/ui/badge";
import { ButtonLink } from "@/components/ui/button";
import { useCan } from "@/features/auth/current-user-provider";
import { ColourBadge, isTicketColour } from "@/features/tickets/colour-badge";
import { TicketLink } from "@/features/tickets/ticket-link";
import type { LinkTicket as Ticket } from "@/lib/api/generated";

interface WallTicketProps {
  ticket: Ticket | null | undefined;
  linkId: string;
}

/**
 * The open ticket about a link on the NOC wall, on one line with its status.
 * A click opens it over the wall, as in the ticket lists. Without a ticket it
 * says so and offers to raise one, so that every tile keeps the same row.
 */
export function WallTicket({ ticket, linkId }: WallTicketProps) {
  const canRaise = useCan("tickets.create");
  return (
    <div className="bg-well rounded-control flex min-h-11 items-center gap-2 px-3 py-1.5 text-sm">
      {ticket ? (
        <>
          <p className="min-w-0 flex-1 truncate" title={ticket.subject}>
            <TicketLink id={ticket.id}>{ticket.code}</TicketLink>{" "}
            <span className="text-ink-soft">{ticket.subject}</span>
          </p>
          {isTicketColour(ticket.status_colour) ? (
            <ColourBadge colour={ticket.status_colour}>
              {ticket.status_name}
            </ColourBadge>
          ) : (
            <Badge>{ticket.status_name}</Badge>
          )}
        </>
      ) : (
        <>
          <p className="text-ink-muted min-w-0 flex-1 truncate">
            No ticket yet
          </p>
          {canRaise && (
            <ButtonLink
              icon={TicketPlus}
              size="small"
              href={`/operations/tickets/new?link=${linkId}`}
            >
              Raise ticket
            </ButtonLink>
          )}
        </>
      )}
    </div>
  );
}
