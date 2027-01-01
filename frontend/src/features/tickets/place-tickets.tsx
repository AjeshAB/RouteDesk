"use client";

import { useCan, useCurrentUser } from "@/features/auth/current-user-provider";
import { CustomerTicketList } from "@/features/customer-tickets/customer-ticket-list";

import type { PlaceKey } from "./place";
import { TicketsPanel } from "./tickets-panel";

/** The tickets on the page of a link, location or project, in both portals. */
export function PlaceTickets({ place }: { place: PlaceKey }) {
  const isStaff = useCurrentUser().portal === "operations";
  if (!useCan("tickets.view")) return null;
  return isStaff ? (
    <TicketsPanel place={place} />
  ) : (
    <CustomerTicketList title="Tickets" place={place} />
  );
}
