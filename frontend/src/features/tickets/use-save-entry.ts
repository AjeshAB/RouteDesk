import { unwrap } from "@/lib/api/client";
import {
  addTicketEntry,
  correctTicketEntry,
  type TicketEntryInput,
} from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

import { mentionedIds } from "./mentions";
import { useTicketPeople } from "./use-ticket-people";

/**
 * Writes in the timeline of a ticket, or corrects the entry with this id.
 * Colleagues whose name follows an @ in a note are told.
 */
export function useSaveEntry(ticketId: string, entryId?: string) {
  const people = useTicketPeople().data ?? [];
  return useChange((entry: TicketEntryInput) => {
    const body = {
      ...entry,
      mentioned_ids: entry.is_public ? [] : mentionedIds(entry.body, people),
    };
    return unwrap(
      entryId
        ? correctTicketEntry({ path: { id: entryId }, body })
        : addTicketEntry({ path: { id: ticketId }, body }),
    );
  });
}
