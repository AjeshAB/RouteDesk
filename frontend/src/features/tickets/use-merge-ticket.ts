import { unwrap } from "@/lib/api/client";
import { mergeTicket } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Merges a ticket into another one. */
export function useMergeTicket(id: string) {
  return useChange((intoId: string) =>
    unwrap(mergeTicket({ path: { id }, body: { into_id: intoId } })),
  );
}
