import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { getTicket } from "@/lib/api/generated";

/** One ticket. */
export function useTicket(id: string) {
  return useQuery({
    queryKey: ["tickets", id],
    queryFn: () => unwrap(getTicket({ path: { id } })),
    // Colleagues work on the same ticket.
    refetchInterval: 10_000,
  });
}
