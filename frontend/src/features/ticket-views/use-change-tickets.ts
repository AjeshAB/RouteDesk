import { unwrap } from "@/lib/api/client";
import { changeTickets, type TicketsChange } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Changes several tickets in the same way. */
export function useChangeTickets() {
  return useChange((body: TicketsChange) => unwrap(changeTickets({ body })));
}
