import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listTicketCandidates } from "@/lib/api/generated";

/** Who can be assigned to a ticket, and how many tickets they have. */
export function useTicketCandidates(id: string) {
  return useQuery({
    queryKey: ["tickets", id, "candidates"],
    queryFn: () => unwrap(listTicketCandidates({ path: { id } })),
  });
}
