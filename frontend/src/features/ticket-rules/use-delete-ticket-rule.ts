import { unwrap } from "@/lib/api/client";
import { deleteTicketRule } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Removes a rule. */
export function useDeleteTicketRule(id: string) {
  return useChange(() => unwrap(deleteTicketRule({ path: { id } })), "delete");
}
