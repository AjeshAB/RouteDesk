import { ApiError } from "@/lib/api/api-error";
import { unwrap } from "@/lib/api/client";
import {
  assignTicket,
  changeTicketStatus,
  changeTickets,
  setTicketTags,
  type Ticket,
  type TicketChange,
  type TicketField,
} from "@/lib/api/generated";

import { DETAIL_PREFIX } from "./detail-key";

/** A card that was put in another column. */
export interface TicketMove {
  ticket: Ticket;
  /** Value of the column it came from. Empty for none. */
  from: string;
  /** Value of the column it goes to. */
  to: string;
}

/** Whether cards can change columns when the board shows this field. */
export function canMoveBy({ key, kind }: TicketField): boolean {
  if (key.startsWith(DETAIL_PREFIX)) {
    return kind === "choice" || kind === "yes_no";
  }
  return ["status", "priority", "type", "team", "assignees", "tags"].includes(
    key,
  );
}

/**
 * Puts one entry of a list in the place of another. Nothing is left when a card
 * goes to the column for tickets without a value.
 */
function swap(list: string[], from: string, to: string): string[] {
  if (!to) return [];
  return [...new Set([...list.filter((item) => item !== from), to])];
}

/** The change for fields with one value. */
function changeFor({ key, kind }: TicketField, to: string): TicketChange {
  switch (key) {
    case "priority":
      return { kind: "priority", priority_id: to };
    case "type":
      return { kind: "type", type_id: to };
    case "team":
      return { kind: "team", team_id: to || null };
    default: {
      const value = kind === "yes_no" ? to === "true" : to || null;
      return {
        kind: "details",
        details: { [key.slice(DETAIL_PREFIX.length)]: value },
      };
    }
  }
}

/** Gives a ticket the value of the column that its card was put in. */
export async function moveTicket(
  field: TicketField,
  { ticket, from, to }: TicketMove,
): Promise<void> {
  const path = { id: ticket.id };
  if (field.key === "status") {
    const body = { from_status_id: from, to_status_id: to };
    await unwrap(changeTicketStatus({ path, body }));
  } else if (field.key === "assignees") {
    const ids = ticket.assignees.map((person) => person.id);
    const body = { user_ids: swap(ids, from, to) };
    await unwrap(assignTicket({ path, body }));
  } else if (field.key === "tags") {
    const body = { tags: swap(ticket.tags, from, to) };
    await unwrap(setTicketTags({ path, body }));
  } else {
    const body = { ticket_ids: [ticket.id], change: changeFor(field, to) };
    const { problems } = await unwrap(changeTickets({ body }));
    if (problems[0]) throw new ApiError("conflict", problems[0].message);
  }
}
