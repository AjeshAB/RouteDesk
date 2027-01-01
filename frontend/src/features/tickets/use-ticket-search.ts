import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { searchTickets, type SearchTicketsRequest } from "@/lib/api/generated";
import { utcOffsetMinutes } from "@/lib/format/utc-offset";

/** One page of the tickets that match, which follows what colleagues do. */
export function useTicketSearch(
  request: Omit<SearchTicketsRequest, "utc_offset_minutes">,
  isEnabled = true,
) {
  return useQuery({
    queryKey: ["tickets", "search", request],
    queryFn: () =>
      unwrap(
        searchTickets({
          body: { ...request, utc_offset_minutes: utcOffsetMinutes() },
        }),
      ),
    // Keeps the old rows on screen while the next ones load.
    placeholderData: keepPreviousData,
    refetchInterval: 10_000,
    enabled: isEnabled,
  });
}
