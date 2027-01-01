import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { groupTickets, type GroupTicketsRequest } from "@/lib/api/generated";
import { utcOffsetMinutes } from "@/lib/format/utc-offset";

/** Every query about groups of tickets starts with this key. */
export const TICKET_GROUPS_KEY = ["tickets", "groups"] as const;

/** Tickets by the value of one field, with the first few of each group. */
export function useTicketGroups(
  request: Omit<GroupTicketsRequest, "utc_offset_minutes">,
) {
  return useQuery({
    queryKey: [...TICKET_GROUPS_KEY, request],
    queryFn: () =>
      unwrap(
        groupTickets({
          body: { ...request, utc_offset_minutes: utcOffsetMinutes() },
        }),
      ),
    placeholderData: keepPreviousData,
    refetchInterval: 10_000,
  });
}
