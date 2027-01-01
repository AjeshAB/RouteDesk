import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listWrittenReplies } from "@/lib/api/generated";

/** The saved replies, filled in for one ticket. */
export function useWrittenReplies(ticketId: string) {
  return useQuery({
    queryKey: ["tickets", ticketId, "saved-replies"],
    queryFn: () => unwrap(listWrittenReplies({ path: { id: ticketId } })),
  });
}
