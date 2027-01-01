import { unwrap } from "@/lib/api/client";
import {
  createTicketType,
  updateTicketType,
  type TicketTypeInput,
} from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Adds a type, or changes the one with this id. */
export function useSaveTicketType(id?: string) {
  return useChange((body: TicketTypeInput) =>
    unwrap(
      id
        ? updateTicketType({ path: { id }, body })
        : createTicketType({ body }),
    ),
  );
}
