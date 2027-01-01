import { unwrap } from "@/lib/api/client";
import {
  createTicketTarget,
  updateTicketTarget,
  type TicketTargetInput,
} from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Adds a time target, or changes the one with this id. */
export function useSaveTicketTarget(id?: string) {
  return useChange((body: TicketTargetInput) =>
    unwrap(
      id
        ? updateTicketTarget({ path: { id }, body })
        : createTicketTarget({ body }),
    ),
  );
}
