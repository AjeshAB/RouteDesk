import { unwrap } from "@/lib/api/client";
import {
  createTicketStatus,
  updateTicketStatus,
  type TicketStatusInput,
} from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Adds a status, or changes the one with this id. */
export function useSaveTicketStatus(id?: string) {
  return useChange((body: TicketStatusInput) =>
    unwrap(
      id
        ? updateTicketStatus({ path: { id }, body })
        : createTicketStatus({ body }),
    ),
  );
}
