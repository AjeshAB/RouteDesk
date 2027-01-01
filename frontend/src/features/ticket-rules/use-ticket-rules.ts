import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listTicketRules } from "@/lib/api/generated";

/** Every rule, in the order in which they act. */
export function useTicketRules() {
  return useQuery({
    queryKey: ["ticket-rules"],
    queryFn: () => unwrap(listTicketRules()),
  });
}
