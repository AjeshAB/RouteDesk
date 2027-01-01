import type { CustomerTicket } from "@/lib/api/generated";

/** Whether a ticket still takes replies. The API decides in the end. */
export function canReply(
  ticket: Pick<
    CustomerTicket,
    "status_group" | "merged_into_id" | "can_reply_until"
  >,
  now = new Date(),
): boolean {
  if (ticket.merged_into_id) return false;
  if (ticket.status_group !== "resolved") return true;
  return Boolean(
    ticket.can_reply_until && new Date(ticket.can_reply_until) > now,
  );
}
