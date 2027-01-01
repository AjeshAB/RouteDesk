import { unwrap } from "@/lib/api/client";
import {
  addTicketEntry,
  correctTicketEntry,
  type TicketEntryInput,
} from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Writes in the timeline of a ticket, or corrects the entry with this id. */
export function useSaveEntry(ticketId: string, entryId?: string) {
  return useChange((body: TicketEntryInput) =>
    unwrap(
      entryId
        ? correctTicketEntry({ path: { id: entryId }, body })
        : addTicketEntry({ path: { id: ticketId }, body }),
    ),
  );
}
