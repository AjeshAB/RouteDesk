"use client";

import { FactList } from "@/components/ui/fact-list";
import { Panel } from "@/components/ui/panel";
import { TextLink } from "@/components/ui/text-link";
import { TicketIcon } from "@/features/tickets/ticket-icon";
import { useCan } from "@/features/auth/current-user-provider";
import type { CustomerTicket } from "@/lib/api/generated";
import { formatDateTime } from "@/lib/format/date-time";

/** What the ticket is about, for the side of its page. */
export function CustomerTicketFacts({ ticket }: { ticket: CustomerTicket }) {
  const canSeeLocations = useCan("locations.view");
  const canSeeLinks = useCan("links.view");
  return (
    <Panel title="About">
      <FactList
        isNarrow
        facts={[
          {
            label: "Kind of request",
            value: (
              <span className="inline-flex items-center gap-1.5">
                <TicketIcon name={ticket.type_icon} />
                {ticket.type_name}
              </span>
            ),
          },
          { label: "Project", value: ticket.project_name },
          {
            label: "Location",
            value:
              canSeeLocations && ticket.location_id ? (
                <TextLink href={`/customer/locations/${ticket.location_id}`}>
                  {ticket.location_name}
                </TextLink>
              ) : (
                ticket.location_name
              ),
          },
          {
            label: "Link",
            value:
              canSeeLinks && ticket.link_id ? (
                <TextLink href={`/customer/links/${ticket.link_id}`}>
                  {ticket.link_code}
                </TextLink>
              ) : (
                ticket.link_code
              ),
          },
          { label: "Raised", value: formatDateTime(ticket.created_at) },
          {
            label: "Closed",
            value: ticket.resolved_at && formatDateTime(ticket.resolved_at),
          },
        ]}
      />
    </Panel>
  );
}
