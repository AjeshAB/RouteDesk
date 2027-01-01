"use client";

import { Accessibility, PointerSensor } from "@dnd-kit/dom";
import { DragDropProvider } from "@dnd-kit/react";
import { useState } from "react";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { useCan } from "@/features/auth/current-user-provider";
import { useRecordFields } from "@/features/fields/use-record-fields";
import { missingDetails } from "@/features/tickets/missing-details";
import { nextStatuses } from "@/features/tickets/next-statuses";
import { StatusDialog } from "@/features/tickets/status-dialog";
import { useTicketOptions } from "@/features/tickets/use-ticket-options";
import type {
  RecordField,
  Ticket,
  TicketField,
  TicketQuery,
  TicketStatus,
} from "@/lib/api/generated";

import { BoardColumnList } from "./board-column";
import { boardColumns, withMove } from "./board-columns";
import { canMoveBy, type TicketMove } from "./move-ticket";
import { useBoardMove } from "./use-board-move";
import { useFieldChoices } from "./use-field-choices";
import { useTicketGroups } from "./use-ticket-groups";

/** How long a closed ticket stays on the board. */
const DONE_DAYS = 14;
/** Cards that a column starts with, and that "Show more" adds. */
const STEP = 20;
/** The most that the API loads for a column. */
const MOST = 100;

/** Cards are dragged by any part, also by the subject, which is a link. */
const SENSORS = [
  PointerSensor.configure({
    preventActivation: ({ target }) =>
      target instanceof Element && target.closest("select") !== null,
  }),
];

interface BoardViewProps {
  query: TicketQuery;
  fields: TicketField[];
  cardFields: string[];
  /** The field that gives the columns. */
  boardBy: TicketField;
  columnOrder: string[];
  hiddenColumns: string[];
}

/** A status change that needs more than a drag. */
interface Question {
  ticket: Ticket;
  status: TicketStatus;
  missing: RecordField[];
}

/** Tickets as cards in columns. Moving a card changes the ticket. */
export function BoardView({
  query,
  fields,
  cardFields,
  boardBy,
  columnOrder,
  hiddenColumns,
}: BoardViewProps) {
  const [limit, setLimit] = useState(STEP);
  const [question, setQuestion] = useState<Question | null>(null);
  const isByStatus = boardBy.key === "status";
  const groups = useTicketGroups({
    query,
    group_by: boardBy.key,
    per_group: limit,
    done_within_days: DONE_DAYS,
  });
  const choices = useFieldChoices()(boardBy);
  const options = useTicketOptions().data;
  const details = useRecordFields("ticket").flatMap((group) => group.fields);
  const canEdit = useCan("tickets.edit");
  const { pending, error, move } = useBoardMove(boardBy);

  if (!groups.data || !options) {
    return groups.error ? <ErrorAlert error={groups.error} /> : <Loading />;
  }
  const all = withMove(
    boardColumns(boardBy, choices, groups.data, columnOrder),
    pending,
  );
  const columns = all.filter((column) => !hiddenColumns.includes(column.value));
  const canMove = canEdit && canMoveBy(boardBy) && !pending;

  /** Moves a card, or asks first for what the new status insists on. */
  function start(next: TicketMove) {
    if (next.from === next.to) return;
    const status = isByStatus
      ? options?.statuses.find((item) => item.id === next.to)
      : undefined;
    if (status) {
      const type = options?.types.find(({ id }) => id === next.ticket.type_id);
      const missing = missingDetails(next.ticket, type, status, details);
      if (status.requires_note || missing.length > 0) {
        setQuestion({ ticket: next.ticket, status, missing });
        return;
      }
    }
    void move(next);
  }

  /** Where a card can go. The type of a ticket can limit its statuses. */
  function targetsOf(ticket: Ticket, from: string) {
    const others = all.filter((column) => column.value !== from);
    const type = options?.types.find(({ id }) => id === ticket.type_id);
    if (!isByStatus || !options || !type) return others;
    const next = nextStatuses(options.statuses, type, from);
    return others.filter((column) =>
      next.some(({ id }) => id === column.value),
    );
  }

  return (
    <>
      <ErrorAlert error={error ?? groups.error} />
      <DragDropProvider
        // They would turn each card into one button, which hides the link and
        // the list inside it. "Move to" is the way without a mouse.
        plugins={(usual) => usual.filter((plugin) => plugin !== Accessibility)}
        sensors={SENSORS}
        onDragEnd={({ canceled, operation }) => {
          const { source, target } = operation;
          if (canceled || !source || !target) return;
          const { ticket, from } = source.data as Omit<TicketMove, "to">;
          start({ ticket, from, to: String(target.data.value) });
        }}
      >
        {/* "relative" keeps hidden labels inside, which would widen the page. */}
        <div className="relative flex items-start gap-3 overflow-x-auto pb-2">
          {columns.map((column) => (
            <BoardColumnList
              key={column.value}
              column={column}
              targetsOf={(ticket) =>
                canMove ? targetsOf(ticket, column.value) : []
              }
              fields={fields}
              cardFields={cardFields.filter((key) => key !== boardBy.key)}
              canMove={canMove}
              note={
                isByStatus &&
                options.statuses.some(
                  ({ id, group }) =>
                    id === column.value && group === "resolved",
                )
                  ? `Last ${DONE_DAYS} days`
                  : undefined
              }
              onMore={
                limit < MOST
                  ? () => setLimit(Math.min(limit + STEP, MOST))
                  : undefined
              }
              onMove={(ticketId, to) => {
                const ticket = column.tickets.find(({ id }) => id === ticketId);
                if (ticket) start({ ticket, from: column.value, to });
              }}
            />
          ))}
        </div>
      </DragDropProvider>
      {!isByStatus && (
        <p className="text-ink-muted text-sm">
          Tickets that were closed more than {DONE_DAYS} days ago are not on the
          board.
        </p>
      )}
      {question && (
        <StatusDialog
          ticket={question.ticket}
          status={question.status}
          missing={question.missing}
          onClose={() => setQuestion(null)}
        />
      )}
    </>
  );
}
