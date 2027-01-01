import { unwrap } from "@/lib/api/client";
import { pinTicketView } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Puts a view in one's own sidebar or takes it out. */
export function usePinTicketView(id: string) {
  return useChange((isPinned: boolean) =>
    unwrap(pinTicketView({ path: { id }, body: { is_pinned: isPinned } })),
  );
}
