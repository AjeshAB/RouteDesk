"use client";

import { useState } from "react";

import { useCustomerTickets } from "@/features/customer-tickets/use-customer-tickets";

import { RecentTickets, type TicketGroup } from "./recent-tickets";

/** The signed-in customer's newest tickets. */
export function CustomerRecentTickets() {
  const [group, setGroup] = useState<TicketGroup>("");
  const tickets = useCustomerTickets({
    group: group || undefined,
    page_size: 5,
  });
  return (
    <RecentTickets
      tickets={tickets.data?.items}
      error={tickets.error}
      group={group}
      onGroup={setGroup}
      allHref="/customer/tickets"
    />
  );
}
