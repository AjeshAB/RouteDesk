import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listTicketFields } from "@/lib/api/generated";

/** What tickets can be filtered, sorted and grouped by. */
export function useTicketFields() {
  return useQuery({
    queryKey: ["ticket-fields"],
    queryFn: () => unwrap(listTicketFields()),
  });
}
