import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { getTicketEmailSettings } from "@/lib/api/generated";

/** What customers are emailed about. */
export function useTicketEmailSettings() {
  return useQuery({
    queryKey: ["ticket-email-settings"],
    queryFn: () => unwrap(getTicketEmailSettings()),
  });
}
