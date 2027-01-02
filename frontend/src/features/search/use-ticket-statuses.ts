import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { getTicketOptions } from "@/lib/api/generated";

/**
 * The ticket statuses with their groups, which tell open tickets from the
 * others. Loaded only when a search asks for that.
 */
export function useTicketStatuses(isWanted: boolean) {
  const options = useQuery({
    // The same key as the other ticket pages, so they share one answer.
    queryKey: ["ticket-options"],
    queryFn: () => unwrap(getTicketOptions()),
    enabled: isWanted,
  });
  return { statuses: options.data?.statuses, isLoading: options.isLoading };
}
