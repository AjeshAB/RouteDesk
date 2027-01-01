import type { Metadata } from "next";

import { TicketRulesPanel } from "@/features/ticket-rules/ticket-rules-panel";

export const metadata: Metadata = { title: "Ticket rules" };

/** What happens to tickets by itself. */
export default function TicketRulesPage() {
  return <TicketRulesPanel />;
}
