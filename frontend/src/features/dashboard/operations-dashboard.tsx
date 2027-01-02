import { MailLogSummaryPanel } from "@/features/mail-logs/mail-log-summary-panel";

import { OpenTickets } from "./open-tickets";
import { TicketTotals } from "./ticket-totals";

/**
 * The first thing staff see: a few ticket counts and the tickets that are not
 * closed. It keeps to tickets on purpose; monitoring has its own pages. People
 * who may see the mail log also get a small summary of it.
 */
export function OperationsDashboard() {
  return (
    <div className="flex flex-col gap-4">
      <TicketTotals />
      <OpenTickets />
      <MailLogSummaryPanel />
    </div>
  );
}
