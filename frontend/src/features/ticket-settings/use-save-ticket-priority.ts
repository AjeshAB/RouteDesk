import { unwrap } from "@/lib/api/client";
import {
  createTicketPriority,
  updateTicketPriority,
  type TicketPriorityInput,
} from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Adds a priority, or changes the one with this id. */
export function useSaveTicketPriority(id?: string) {
  return useChange((body: TicketPriorityInput) =>
    unwrap(
      id
        ? updateTicketPriority({ path: { id }, body })
        : createTicketPriority({ body }),
    ),
  );
}
