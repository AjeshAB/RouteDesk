import { unwrap } from "@/lib/api/client";
import { setTicketTags } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Replaces the tags of a ticket. */
export function useSetTicketTags(id: string) {
  return useChange((tags: string[]) =>
    unwrap(setTicketTags({ path: { id }, body: { tags } })),
  );
}
