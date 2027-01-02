import { unwrap } from "@/lib/api/client";
import { deleteTicket } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Removes a ticket. */
export function useDeleteTicket(id: string) {
  return useChange(() => unwrap(deleteTicket({ path: { id } })), "delete");
}
