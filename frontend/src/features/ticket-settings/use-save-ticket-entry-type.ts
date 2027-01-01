import { unwrap } from "@/lib/api/client";
import {
  createTicketEntryType,
  updateTicketEntryType,
  type TicketEntryTypeInput,
} from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Adds a kind of entry, or changes the one with this id. */
export function useSaveTicketEntryType(id?: string) {
  return useChange((body: TicketEntryTypeInput) =>
    unwrap(
      id
        ? updateTicketEntryType({ path: { id }, body })
        : createTicketEntryType({ body }),
    ),
  );
}
