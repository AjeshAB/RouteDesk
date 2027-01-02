"use client";

import { PropertyList } from "@/components/ui/property-list";
import { SideSection } from "@/components/ui/side-section";
import { TextLink } from "@/components/ui/text-link";
import type { Ticket } from "@/lib/api/generated";
import { formatDateTime } from "@/lib/format/date-time";

import { AssigneesValue } from "./assignees-value";
import { ColourBadge } from "./colour-badge";
import { TicketIcon } from "./ticket-icon";

/**
 * Who works on a ticket, what it is about and who raised it, as short rows
 * for the side column.
 */
export function TicketProperties({ ticket }: { ticket: Ticket }) {
  return (
    <SideSection title="Details">
      <PropertyList
        properties={[
          { label: "Assigned to", value: <AssigneesValue ticket={ticket} /> },
          { label: "Team", value: ticket.team_name ?? "No team" },
          {
            label: "Priority",
            value: (
              <ColourBadge colour={ticket.priority_colour}>
                {ticket.priority_name}
              </ColourBadge>
            ),
          },
          {
            label: "Type",
            value: (
              <span className="inline-flex items-center gap-1.5">
                <TicketIcon name={ticket.type_icon} />
                {ticket.type_name}
              </span>
            ),
          },
          {
            label: "Project",
            value: ticket.project_id && (
              <TextLink href={`/operations/projects/${ticket.project_id}`}>
                {ticket.project_name}
              </TextLink>
            ),
          },
          {
            label: "Location",
            value: ticket.location_id && (
              <TextLink href={`/operations/locations/${ticket.location_id}`}>
                {ticket.location_name}
              </TextLink>
            ),
          },
          {
            label: "Link",
            value: ticket.link_id && (
              <TextLink href={`/operations/links/${ticket.link_id}`}>
                {ticket.isp_name}, {ticket.link_code}
              </TextLink>
            ),
          },
          {
            label: "Customer sees it",
            value: ticket.project_id && (ticket.is_for_customer ? "Yes" : "No"),
          },
          {
            label: "Raised by",
            value: ticket.sender
              ? `${ticket.sender}, by email`
              : ticket.created_by_name,
          },
          { label: "Raised", value: formatDateTime(ticket.created_at) },
          {
            label: "Done",
            value: ticket.resolved_at && formatDateTime(ticket.resolved_at),
          },
        ]}
      />
    </SideSection>
  );
}
