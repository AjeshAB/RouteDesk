import { unwrap } from "@/lib/api/client";
import { deleteTicketView } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Removes a view. */
export function useDeleteTicketView(id: string) {
  return useChange(() => unwrap(deleteTicketView({ path: { id } })), "delete");
}
