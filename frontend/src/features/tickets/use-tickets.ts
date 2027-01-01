import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listTickets, type ListTicketsData } from "@/lib/api/generated";

/** Search text, filters and page of the ticket list. */
export type TicketQuery = NonNullable<ListTicketsData["query"]>;

/** One page of tickets, which follows what colleagues do. */
export function useTickets(query: TicketQuery) {
  return useQuery({
    queryKey: ["tickets", "list", query],
    queryFn: () => unwrap(listTickets({ query })),
    // Keeps the old rows on screen while the next ones load.
    placeholderData: keepPreviousData,
    refetchInterval: 10_000,
  });
}
