import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listTicketTags } from "@/lib/api/generated";

/** Every tag that a ticket has. */
export function useTicketTags() {
  return useQuery({
    queryKey: ["ticket-tags"],
    queryFn: () => unwrap(listTicketTags()),
  });
}
