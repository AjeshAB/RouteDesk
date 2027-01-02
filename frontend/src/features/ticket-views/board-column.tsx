"use client";

import { ChevronDown } from "lucide-react";
import { useDroppable } from "@dnd-kit/react";
import { useId } from "react";

import { Button } from "@/components/ui/button";
import type { Ticket, TicketField } from "@/lib/api/generated";

import type { BoardColumn } from "./board-columns";
import { TicketCard } from "./ticket-card";

interface BoardColumnListProps {
  column: BoardColumn;
  /** The columns that a card can be moved to. */
  targetsOf: (ticket: Ticket) => BoardColumn[];
  fields: TicketField[];
  cardFields: string[];
  canMove: boolean;
  /** Says that the column leaves something out. */
  note?: string;
  /** Loads more cards. Leave out if that is not possible. */
  onMore?: () => void;
  onMove: (ticketId: string, to: string) => void;
}

/** One column of the board with its cards. */
export function BoardColumnList({
  column,
  targetsOf,
  fields,
  cardFields,
  canMove,
  note,
  onMore,
  onMove,
}: BoardColumnListProps) {
  const titleId = useId();
  const { ref, isDropTarget } = useDroppable({
    id: `column/${column.value}`,
    data: { value: column.value },
    disabled: !canMove,
  });
  const hidden = column.total - column.tickets.length;
  return (
    <section
      ref={ref}
      aria-labelledby={titleId}
      className={`rounded-panel flex w-72 shrink-0 flex-col gap-3 p-3 ${isDropTarget ? "bg-brand-soft" : "bg-well"}`}
    >
      <header className="px-1">
        <h2 id={titleId} className="flex justify-between gap-2 font-semibold">
          {column.label}
          <span className="text-ink-muted font-medium">{column.total}</span>
        </h2>
        {note && <p className="text-ink-muted text-sm">{note}</p>}
      </header>
      <ul className="flex flex-col gap-2">
        {column.tickets.map((ticket) => (
          <TicketCard
            key={ticket.id}
            ticket={ticket}
            column={column.value}
            targets={targetsOf(ticket)}
            fields={fields}
            cardFields={cardFields}
            onMove={(to) => onMove(ticket.id, to)}
          />
        ))}
      </ul>
      {column.total === 0 && (
        <p className="text-ink-muted px-1 pb-2 text-sm">No tickets.</p>
      )}
      {hidden > 0 &&
        (onMore ? (
          <Button icon={ChevronDown} onClick={onMore}>
            Show more ({hidden})
          </Button>
        ) : (
          <p className="text-ink-muted px-1 text-sm">
            {hidden} more. Add a filter to see them.
          </p>
        ))}
    </section>
  );
}
