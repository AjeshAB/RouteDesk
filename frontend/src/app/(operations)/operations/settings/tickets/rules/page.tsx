import type { Metadata } from "next";

import { PageHeader } from "@/components/ui/page-header";
import { TicketRulesPanel } from "@/features/ticket-rules/ticket-rules-panel";

export const metadata: Metadata = { title: "Ticket rules" };

/** What happens to tickets by itself. */
export default function TicketRulesPage() {
  return (
    <>
      <PageHeader
        title="Rules for tickets"
        description="What happens to tickets by itself."
      />
      <TicketRulesPanel />
    </>
  );
}
