import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listTicketTimeline } from "@/lib/api/generated";

/** One page of what was written about a ticket and what changed. */
export function useTicketTimeline(id: string, page: number) {
  return useQuery({
    queryKey: ["tickets", id, "timeline", page],
    queryFn: () =>
      unwrap(listTicketTimeline({ path: { id }, query: { page } })),
    placeholderData: keepPreviousData,
    refetchInterval: 10_000,
  });
}
