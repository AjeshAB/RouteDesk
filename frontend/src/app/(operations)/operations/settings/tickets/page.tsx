import type { Metadata } from "next";

import { TicketSettings } from "@/features/ticket-settings/ticket-settings";

export const metadata: Metadata = { title: "Ticket settings" };

/** Statuses, types, priorities and everything else that shapes tickets. */
export default function TicketSettingsPage() {
  return <TicketSettings />;
}
