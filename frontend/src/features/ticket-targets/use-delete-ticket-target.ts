import { unwrap } from "@/lib/api/client";
import { deleteTicketTarget } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Removes a time target. */
export function useDeleteTicketTarget(id: string) {
  return useChange(
    () => unwrap(deleteTicketTarget({ path: { id } })),
    "delete",
  );
}
