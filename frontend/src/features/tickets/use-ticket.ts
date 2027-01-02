import { queryOptions, useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { getTicket } from "@/lib/api/generated";

/**
 * How one ticket is loaded. Shared, so that a list can load a ticket ahead of
 * a click, into the same place that its page reads from.
 */
export function ticketQuery(id: string) {
  return queryOptions({
    queryKey: ["tickets", id],
    queryFn: () => unwrap(getTicket({ path: { id } })),
  });
}

/** One ticket. */
export function useTicket(id: string) {
  return useQuery({
    ...ticketQuery(id),
    // Colleagues work on the same ticket.
    refetchInterval: 10_000,
  });
}
