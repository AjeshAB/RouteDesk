"use client";

import { useDraggable } from "@dnd-kit/react";

import { TextLink } from "@/components/ui/text-link";
import type { Ticket, TicketField } from "@/lib/api/generated";

import type { BoardColumn } from "./board-columns";
import { TicketValue } from "./ticket-value";

interface TicketCardProps {
  ticket: Ticket;
  /** Value of the column that the card is in. */
  column: string;
  /** Where the card can go. Empty if it cannot move. */
  targets: BoardColumn[];
  fields: TicketField[];
  /** Keys of the fields below the subject. */
  cardFields: string[];
  onMove: (to: string) => void;
}

/** A ticket on the board, to drag or to move with its list "Move to". */
export function TicketCard({
  ticket,
  column,
  targets,
  fields,
  cardFields,
  onMove,
}: TicketCardProps) {
  const canMove = targets.length > 0;
  const { ref, isDragging } = useDraggable({
    // One ticket can be in the columns of two people.
    id: `${column}/${ticket.id}`,
    data: { ticket, from: column },
    disabled: !canMove,
  });
  return (
    <li
      ref={ref}
      className={`rounded-control border-line bg-panel flex flex-col gap-2 border p-3 ${canMove ? "cursor-grab" : ""} ${isDragging ? "shadow-lg" : ""}`}
    >
      <div>
        <span className="text-ink-muted block text-sm">{ticket.code}</span>
        <TextLink href={`/operations/tickets/${ticket.id}`}>
          {ticket.subject}
        </TextLink>
      </div>
      <dl className="flex flex-wrap items-center gap-x-3 gap-y-1 text-sm">
        {cardFields.map((key) => {
          const field = fields.find((item) => item.key === key);
          return (
            field && (
              <div key={key} className="min-w-0 break-words empty:hidden">
                <dt className="sr-only">{field.label}</dt>
                <dd>
                  <TicketValue ticket={ticket} field={key} />
                </dd>
              </div>
            )
          );
        })}
      </dl>
      {canMove && (
        <select
          aria-label={`Move ${ticket.code} to`}
          className="rounded-control text-ink-muted hover:bg-well -mx-1 min-h-9 text-sm"
          value=""
          // The prefix tells "No team" apart from no choice at all.
          onChange={(event) => onMove(event.target.value.slice(3))}
        >
          <option value="" disabled>
            Move to…
          </option>
          {targets.map((target) => (
            <option key={target.value} value={`to:${target.value}`}>
              {target.label}
            </option>
          ))}
        </select>
      )}
    </li>
  );
}
