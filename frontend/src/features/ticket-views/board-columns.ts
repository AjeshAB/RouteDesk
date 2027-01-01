import type { Ticket, TicketField, TicketGroup } from "@/lib/api/generated";

import { groupLabel } from "./group-label";
import type { FieldChoice } from "./use-field-choices";

/** One column of the board. */
export interface BoardColumn {
  /** The value that its tickets have. Empty for tickets without one. */
  value: string;
  label: string;
  total: number;
  tickets: Ticket[];
}

/** Fields that every ticket has a value in. */
const ALWAYS_FILLED = ["status", "status_group", "type", "priority"];

/**
 * Works out the columns of the board, including those without tickets, so that
 * a card can be moved there.
 *
 * `order` holds values that were put in another order. The rest follows as the
 * field has them, so a status that is added later shows up by itself.
 */
export function boardColumns(
  field: TicketField,
  choices: FieldChoice[],
  groups: TicketGroup[],
  order: string[],
): BoardColumn[] {
  const inUse = choices.filter((choice) => !choice.isOld);
  const values = [
    ...(ALWAYS_FILLED.includes(field.key) || field.kind === "yes_no"
      ? []
      : [""]),
    ...inUse.map((choice) => choice.value),
    // What is switched off or unknown only shows while tickets have it.
    ...groups.map((group) => group.value ?? ""),
  ];
  const unique = [...new Set(values)];
  const place = (value: string) => {
    const index = order.indexOf(value);
    return index < 0 ? order.length : index;
  };
  return unique
    .sort((a, b) => place(a) - place(b))
    .map((value) => {
      const group = groups.find((item) => (item.value ?? "") === value);
      const tickets = group?.tickets ?? [];
      return {
        value,
        label: groupLabel(field, value, choices, tickets),
        total: group?.total ?? 0,
        tickets,
      };
    });
}

/** Shows a card in its new column while the change is on its way. */
export function withMove(
  columns: BoardColumn[],
  move: { ticket: Ticket; from: string; to: string } | null,
): BoardColumn[] {
  if (!move) return columns;
  return columns.map((column) => {
    const others = column.tickets.filter(({ id }) => id !== move.ticket.id);
    const had = others.length < column.tickets.length;
    if (column.value === move.to) {
      return {
        ...column,
        tickets: [move.ticket, ...others],
        total: column.total + (had ? 0 : 1),
      };
    }
    if (column.value === move.from && had) {
      return { ...column, tickets: others, total: column.total - 1 };
    }
    return column;
  });
}
