import { unwrap } from "@/lib/api/client";
import { changeTicketStatus, type StatusChange } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Moves a ticket to another status. */
export function useChangeTicketStatus(id: string) {
  return useChange(
    (body: StatusChange) => unwrap(changeTicketStatus({ path: { id }, body })),
    "status",
  );
}
