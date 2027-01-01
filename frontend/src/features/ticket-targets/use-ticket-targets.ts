import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listTicketTargets } from "@/lib/api/generated";

/** Every time target. */
export function useTicketTargets() {
  return useQuery({
    queryKey: ["ticket-targets"],
    queryFn: () => unwrap(listTicketTargets()),
  });
}
