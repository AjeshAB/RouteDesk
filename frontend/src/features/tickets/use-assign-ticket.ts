import { unwrap } from "@/lib/api/client";
import { assignTicket } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Replaces the people who work on a ticket. */
export function useAssignTicket(id: string) {
  return useChange((userIds: string[]) =>
    unwrap(assignTicket({ path: { id }, body: { user_ids: userIds } })),
  );
}
