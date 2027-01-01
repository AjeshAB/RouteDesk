import type { Metadata } from "next";

import { PageHeader } from "@/components/ui/page-header";
import { TicketSettings } from "@/features/ticket-settings/ticket-settings";

export const metadata: Metadata = { title: "Ticket settings" };

/** Statuses, types, priorities and everything else that shapes tickets. */
export default function TicketSettingsPage() {
  return (
    <>
      <PageHeader
        title="Statuses and types"
        description="What tickets can be, and how they start."
      />
      <TicketSettings />
    </>
  );
}
