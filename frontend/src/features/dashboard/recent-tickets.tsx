import { ArrowRight } from "lucide-react";

import { ButtonLink } from "@/components/ui/button";
import { ChoiceTabs } from "@/components/ui/choice-tabs";
import { DataTable } from "@/components/ui/data-table";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import { CUSTOMER_STATUS_GROUPS } from "@/features/customer-tickets/customer-status-groups";
import { CustomerTicketStatus } from "@/features/customer-tickets/customer-ticket-status";
import type { CustomerTicket, StatusGroup } from "@/lib/api/generated";
import { formatDateTime } from "@/lib/format/date-time";

import { RecordLink } from "./record-link";

/** Which tickets to show. Empty for all of them. */
export type TicketGroup = StatusGroup | "";

interface RecentTicketsProps {
  /** Missing while they load. */
  tickets: CustomerTicket[] | undefined;
  error?: unknown;
  group: TicketGroup;
  onGroup: (group: TicketGroup) => void;
  /** Leave out if there is no such page. */
  allHref?: string;
}

const TABS: { value: TicketGroup; label: string }[] = [
  { value: "", label: "All" },
  ...CUSTOMER_STATUS_GROUPS,
];

/** The newest tickets of the customer. */
export function RecentTickets({
  tickets,
  error,
  group,
  onGroup,
  allHref,
}: RecentTicketsProps) {
  return (
    <Panel
      title="Recent tickets"
      actions={
        allHref && (
          <ButtonLink icon={ArrowRight} href={allHref}>
            All tickets
          </ButtonLink>
        )
      }
    >
      <ChoiceTabs
        label="Status"
        options={TABS}
        value={group}
        onChange={onGroup}
      />
      <ErrorAlert error={error} />
      {!tickets && !error && <Loading />}
      {tickets && (
        <DataTable
          caption="Recent tickets"
          rows={tickets}
          rowKey={(ticket) => ticket.id}
          emptyMessage={group ? "No tickets match." : "No tickets yet."}
          columns={[
            {
              header: "Ticket",
              render: (ticket) => (
                <>
                  <RecordLink path={`/tickets/${ticket.id}`}>
                    {ticket.subject}
                  </RecordLink>
                  <span className="text-ink-muted block text-sm">
                    {ticket.code}, {ticket.type_name}
                  </span>
                </>
              ),
            },
            {
              header: "Status",
              render: (ticket) => <CustomerTicketStatus ticket={ticket} />,
            },
            {
              header: "About",
              render: (ticket) => ticket.location_name ?? ticket.project_name,
            },
            {
              header: "Raised",
              render: (ticket) => formatDateTime(ticket.created_at),
            },
          ]}
        />
      )}
    </Panel>
  );
}
