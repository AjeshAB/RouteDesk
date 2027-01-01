import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { getTicketOptions } from "@/lib/api/generated";

/** The statuses, types, priorities and other lists of tickets, in order. */
export function useTicketOptions() {
  return useQuery({
    queryKey: ["ticket-options"],
    queryFn: () => unwrap(getTicketOptions()),
  });
}
