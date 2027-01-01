"use client";

import { DataTable, type Column } from "@/components/ui/data-table";
import { TextLink } from "@/components/ui/text-link";
import type { Ticket, TicketField } from "@/lib/api/generated";

import { TicketValue } from "./ticket-value";

interface TicketTableProps {
  caption: string;
  tickets: Ticket[];
  fields: TicketField[];
  /** Keys of the columns after the subject, in order. */
  columns: string[];
  /** Ids of the ticked tickets. Leave out for a table without tick boxes. */
  selected?: string[];
  onSelect?: (ids: string[]) => void;
}

/** Tickets as rows. The subject with the number always comes first. */
export function TicketTable({
  caption,
  tickets,
  fields,
  columns,
  selected,
  onSelect,
}: TicketTableProps) {
  const subject: Column<Ticket> = {
    header: "Ticket",
    render: (ticket) => (
      <>
        <TextLink href={`/operations/tickets/${ticket.id}`}>
          {ticket.subject}
        </TextLink>
        <span className="text-ink-muted block text-sm">{ticket.code}</span>
      </>
    ),
  };
  const others = columns
    .filter((key) => key !== "subject" && key !== "code")
    .flatMap((key) => {
      const field = fields.find((item) => item.key === key);
      if (!field) return [];
      return {
        header: field.label,
        render: (ticket: Ticket) => <TicketValue ticket={ticket} field={key} />,
      };
    });
  return (
    <DataTable
      caption={caption}
      columns={[subject, ...others]}
      rows={tickets}
      rowKey={(ticket) => ticket.id}
      emptyMessage="No tickets match."
      selection={
        selected &&
        onSelect && {
          keys: selected,
          nameOf: (ticket) => ticket.code,
          onChange: onSelect,
        }
      }
    />
  );
}
