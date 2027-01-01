import type { Metadata } from "next";

import { TicketTargetsPanel } from "@/features/ticket-targets/ticket-targets-panel";
import { WorkCalendarsPanel } from "@/features/work-calendars/work-calendars-panel";

export const metadata: Metadata = { title: "Time targets" };

/** How soon tickets have to be done, and in which hours. */
export default function TicketTimesPage() {
  return (
    <>
      <TicketTargetsPanel />
      <WorkCalendarsPanel />
    </>
  );
}
