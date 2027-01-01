import { Badge } from "@/components/ui/badge";
import { StageBadge } from "@/features/links/link-stage";
import { ColourBadge } from "@/features/tickets/colour-badge";
import { TicketIcon } from "@/features/tickets/ticket-icon";
import { TimeBadge } from "@/features/tickets/time-badge";
import { STATUS_GROUPS } from "@/features/ticket-settings/status-groups";
import type { Ticket } from "@/lib/api/generated";
import { formatDate } from "@/lib/format/date";
import { formatDateTime } from "@/lib/format/date-time";

import { DETAIL_PREFIX } from "./detail-key";

/** What an optional detail holds. */
function describeDetail(value: unknown) {
  if (value === undefined || value === null) return null;
  if (typeof value === "boolean") return value ? "Yes" : "No";
  const text = String(value);
  return /^\d{4}-\d{2}-\d{2}$/.test(text) ? formatDate(text) : text;
}

/** What a ticket has in one field, for lists and cards. Empty for nothing. */
export function TicketValue({
  ticket,
  field,
}: {
  ticket: Ticket;
  /** Key of the field. */
  field: string;
}) {
  if (field.startsWith(DETAIL_PREFIX)) {
    return describeDetail(ticket.details[field.slice(DETAIL_PREFIX.length)]);
  }
  switch (field) {
    case "code":
      return ticket.code;
    case "subject":
      return ticket.subject;
    case "description":
      return <span className="line-clamp-2">{ticket.description}</span>;
    case "status":
      return (
        <ColourBadge colour={ticket.status_colour}>
          {ticket.status_name}
        </ColourBadge>
      );
    case "status_group":
      return STATUS_GROUPS[ticket.status_group].label;
    case "priority":
      return (
        <ColourBadge colour={ticket.priority_colour}>
          {ticket.priority_name}
        </ColourBadge>
      );
    case "type":
      return (
        <span className="inline-flex items-center gap-1.5">
          <TicketIcon name={ticket.type_icon} />
          {ticket.type_name}
        </span>
      );
    case "team":
      return ticket.team_name;
    case "assignees":
      return ticket.assignees.map((person) => person.full_name).join(", ");
    case "followers":
      return ticket.followers.map((person) => person.full_name).join(", ");
    case "time_state":
      return <TimeBadge times={ticket.times} />;
    case "due_at":
      return (
        ticket.times.next_due_at && formatDateTime(ticket.times.next_due_at)
      );
    case "tags":
      return (
        <span className="flex flex-wrap gap-1">
          {ticket.tags.map((tag) => (
            <Badge key={tag}>{tag}</Badge>
          ))}
        </span>
      );
    case "project":
      return ticket.project_name;
    case "location":
      return ticket.location_name;
    case "link":
      return ticket.link_code;
    case "isp":
      return ticket.isp_name;
    case "other_link_works":
      return describeDetail(ticket.other_link_works);
    case "link_stage":
      return ticket.link_stage && <StageBadge stage={ticket.link_stage} />;
    case "is_for_customer":
      return ticket.is_for_customer ? "Customer sees it" : "Staff only";
    case "awaits_reply":
      return ticket.awaits_reply && <Badge tone="warn">Customer waits</Badge>;
    case "created_by":
      return ticket.created_by_name ?? ticket.sender;
    case "created_at":
      return formatDateTime(ticket.created_at);
    case "updated_at":
      return formatDateTime(ticket.updated_at);
    case "resolved_at":
      return ticket.resolved_at && formatDateTime(ticket.resolved_at);
    default:
      return null;
  }
}
