import { useTicketSearch } from "@/features/tickets/use-ticket-search";
import type { TicketCondition } from "@/lib/api/generated";

/**
 * How many tickets meet these conditions. It asks for one row only, because the
 * answer carries the total of all pages.
 */
export function useTicketCount(conditions: TicketCondition[]) {
  const search = useTicketSearch({ query: { conditions }, page_size: 1 });
  return { count: search.data?.total, error: search.error };
}
