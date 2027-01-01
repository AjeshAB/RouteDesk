import { unwrap } from "@/lib/api/client";
import { type TicketInput, updateTicket } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Changes what a ticket says. */
export function useUpdateTicket(id: string) {
  return useChange((body: TicketInput) =>
    unwrap(updateTicket({ path: { id }, body })),
  );
}
