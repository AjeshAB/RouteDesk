import type { Metadata } from "next";

import { PageHeader } from "@/components/ui/page-header";
import { TicketTargetsPanel } from "@/features/ticket-targets/ticket-targets-panel";
import { WorkCalendarsPanel } from "@/features/work-calendars/work-calendars-panel";

export const metadata: Metadata = { title: "Time targets" };

/** How soon tickets have to be done, and in which hours. */
export default function TicketTimesPage() {
  return (
    <>
      <PageHeader
        title="Time targets"
        description="How soon tickets have to be done, and in which hours."
      />
      <TicketTargetsPanel />
      <WorkCalendarsPanel />
    </>
  );
}
