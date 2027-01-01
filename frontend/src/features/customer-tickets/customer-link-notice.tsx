"use client";

import { OpenTicketsNotice } from "@/features/tickets/open-tickets-notice";

import { useCustomerTickets } from "./use-customer-tickets";

/** Shows the customer the tickets of a link that are not done. */
export function CustomerLinkNotice({ linkId }: { linkId: string }) {
  const tickets = useCustomerTickets({ link_id: linkId });
  const open = (tickets.data?.items ?? []).filter(
    (ticket) => ticket.status_group !== "resolved",
  );
  return <OpenTicketsNotice tickets={open} path="/customer/tickets" />;
}
