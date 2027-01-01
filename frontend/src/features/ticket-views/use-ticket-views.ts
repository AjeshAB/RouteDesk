import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listTicketViews } from "@/lib/api/generated";

/** The shared views and the person's own. The first one opens by itself. */
export function useTicketViews(isEnabled = true) {
  return useQuery({
    queryKey: ["ticket-views"],
    queryFn: () => unwrap(listTicketViews()),
    enabled: isEnabled,
  });
}
