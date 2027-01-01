import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { getCustomerTicket } from "@/lib/api/generated";

/** One of the customer's own tickets. */
export function useCustomerTicket(id: string) {
  return useQuery({
    queryKey: ["customer-tickets", id],
    queryFn: () => unwrap(getCustomerTicket({ path: { id } })),
    // Staff can answer at any time.
    refetchInterval: 10_000,
  });
}
