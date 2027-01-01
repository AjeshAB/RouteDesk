"use client";

import { useCan } from "@/features/auth/current-user-provider";

import { OpenTicketsNotice } from "./open-tickets-notice";
import { useTicketSearch } from "./use-ticket-search";

/** Shows staff the tickets of a link that are not done. */
export function LinkTicketsNotice({ linkId }: { linkId: string }) {
  const tickets = useTicketSearch(
    {
      query: {
        conditions: [
          {
            field: "status_group",
            operator: "is_any_of",
            values: ["open", "paused"],
          },
        ],
      },
      place: { link_id: linkId },
      page_size: 5,
    },
    useCan("tickets.view"),
  );
  return (
    <OpenTicketsNotice
      tickets={tickets.data?.items ?? []}
      path="/operations/tickets"
    />
  );
}
