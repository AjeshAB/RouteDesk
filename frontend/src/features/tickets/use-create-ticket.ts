import { unwrap } from "@/lib/api/client";
import { createTicket, type TicketInput } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Raises a ticket. */
export function useCreateTicket() {
  return useChange((body: TicketInput) => unwrap(createTicket({ body })));
}
