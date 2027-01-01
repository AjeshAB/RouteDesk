import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listCustomerTicketTypes } from "@/lib/api/generated";

/** What customers can raise tickets for. */
export function useCustomerTicketTypes() {
  return useQuery({
    queryKey: ["customer-ticket-types"],
    queryFn: () => unwrap(listCustomerTicketTypes()),
  });
}
