import { OpenTickets } from "./open-tickets";
import { TicketTotals } from "./ticket-totals";

/**
 * The first thing staff see: a few ticket counts and the tickets that are not
 * closed. It keeps to tickets on purpose; monitoring has its own pages.
 */
export function OperationsDashboard() {
  return (
    <div className="flex flex-col gap-4">
      <TicketTotals />
      <OpenTickets />
    </div>
  );
}
