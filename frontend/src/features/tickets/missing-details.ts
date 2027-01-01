import { isFilled } from "@/features/fields/is-filled";
import type {
  RecordField,
  Ticket,
  TicketStatus,
  TicketType,
} from "@/lib/api/generated";

/**
 * The details that a status insists on and a ticket does not have. Those that
 * its type does not ask for do not count.
 */
export function missingDetails(
  ticket: Pick<Ticket, "details">,
  type: Pick<TicketType, "hidden_fields"> | undefined,
  status: Pick<TicketStatus, "required_fields">,
  fields: RecordField[],
): RecordField[] {
  return fields.filter(
    (field) =>
      status.required_fields?.includes(field.key) &&
      !type?.hidden_fields?.includes(field.key) &&
      !isFilled(field, ticket.details),
  );
}
