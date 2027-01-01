import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import {
  listCustomerTickets,
  type ListCustomerTicketsData,
} from "@/lib/api/generated";

/** One page of the customer's own tickets, which follows what staff do. */
export function useCustomerTickets(
  query: NonNullable<ListCustomerTicketsData["query"]>,
) {
  return useQuery({
    queryKey: ["customer-tickets", "list", query],
    queryFn: () => unwrap(listCustomerTickets({ query })),
    // Keeps the old rows on screen while the next ones load.
    placeholderData: keepPreviousData,
    refetchInterval: 10_000,
  });
}
