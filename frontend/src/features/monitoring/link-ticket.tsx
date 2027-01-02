"use client";

import { Badge } from "@/components/ui/badge";
import { ButtonLink } from "@/components/ui/button";
import { TextLink } from "@/components/ui/text-link";
import { useCan } from "@/features/auth/current-user-provider";
import { BoostButton } from "@/features/tickets/boost-button";
import { ColourBadge, isTicketColour } from "@/features/tickets/colour-badge";
import { TicketLink } from "@/features/tickets/ticket-link";
import type { MonitoredLink } from "@/lib/api/generated";

import { raiseTicketAddress } from "./raise-ticket-address";

/**
 * The open ticket about a link in live monitoring, with its status, priority
 * and a boost. Without one it offers to raise a ticket, filled in from the
 * link, so that the problem and its ticket are one click apart.
 */
export function LinkTicket({ link }: { link: MonitoredLink }) {
  const canRaise = useCan("tickets.create");
  const { ticket } = link;
  if (!ticket) {
    return canRaise ? (
      <ButtonLink size="small" href={raiseTicketAddress(link)}>
        Create ticket
      </ButtonLink>
    ) : (
      <span className="text-ink-muted">None</span>
    );
  }
  return (
    <div className="flex max-w-72 min-w-48 flex-col gap-1.5">
      <p className="truncate" title={ticket.subject}>
        <TicketLink id={ticket.id}>{ticket.code}</TicketLink>{" "}
        <span className="text-ink-soft">{ticket.subject}</span>
      </p>
      <div className="flex flex-wrap items-center gap-1.5">
        <Colour name={ticket.status_name} colour={ticket.status_colour} />
        <Colour name={ticket.priority_name} colour={ticket.priority_colour} />
        <BoostButton ticket={ticket} size="small" />
      </div>
      {ticket.other_count > 0 && (
        <span className="text-sm">
          <TextLink href={`/operations/links/${link.link_id}?tab=tickets`}>
            {ticket.other_count === 1
              ? "1 more open ticket"
              : `${ticket.other_count} more open tickets`}
          </TextLink>
        </span>
      )}
    </div>
  );
}

/** A status or priority in its colour, or plain if the colour is not known. */
function Colour({ name, colour }: { name: string; colour: string }) {
  return isTicketColour(colour) ? (
    <ColourBadge colour={colour}>{name}</ColourBadge>
  ) : (
    <Badge>{name}</Badge>
  );
}
