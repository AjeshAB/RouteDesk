import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listCustomerReplies } from "@/lib/api/generated";

/** The messages of a ticket, oldest first. */
export function useCustomerReplies(id: string) {
  return useQuery({
    queryKey: ["customer-tickets", id, "replies"],
    queryFn: () => unwrap(listCustomerReplies({ path: { id } })),
    // Staff can answer at any time.
    refetchInterval: 10_000,
  });
}
