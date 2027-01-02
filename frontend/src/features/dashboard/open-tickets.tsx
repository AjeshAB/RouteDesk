"use client";

import { ArrowRight } from "lucide-react";
import { useState } from "react";

import { ButtonLink } from "@/components/ui/button";
import { DataTable } from "@/components/ui/data-table";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Pagination } from "@/components/ui/pagination";
import { Panel } from "@/components/ui/panel";
import { ColourBadge } from "@/features/tickets/colour-badge";
import { TicketLink } from "@/features/tickets/ticket-link";
import { TimeBadge } from "@/features/tickets/time-badge";
import { useTicketSearch } from "@/features/tickets/use-ticket-search";
import { formatDateTime } from "@/lib/format/date-time";

import { NOT_CLOSED } from "./ticket-figures";

/**
 * Every ticket that is not closed, the one due first at the top. Tickets
 * without a time target come last.
 */
export function OpenTickets() {
  const [page, setPage] = useState(1);
  const tickets = useTicketSearch({
    query: {
      conditions: [NOT_CLOSED],
      sort: { field: "due_at", is_descending: false },
    },
    page,
    page_size: 10,
  });
  return (
    <Panel
      title="Tickets not closed"
      description="Open and paused tickets of every team, the one due first at the top."
      actions={
        <ButtonLink icon={ArrowRight} href="/operations/tickets">
          All tickets
        </ButtonLink>
      }
    >
      <ErrorAlert error={tickets.error} />
      {tickets.isPending && <Loading />}
      {tickets.data && (
        <>
          <DataTable
            caption="Tickets not closed"
            columns={[
              {
                header: "Ticket",
                render: (ticket) => (
                  <>
                    <TicketLink id={ticket.id}>{ticket.subject}</TicketLink>
                    <span className="text-ink-muted block text-sm">
                      {ticket.code}, {ticket.type_name}
                    </span>
                  </>
                ),
              },
              {
                header: "Status",
                render: (ticket) => (
                  <ColourBadge colour={ticket.status_colour}>
                    {ticket.status_name}
                  </ColourBadge>
                ),
              },
              {
                header: "Priority",
                render: (ticket) => (
                  <ColourBadge colour={ticket.priority_colour}>
                    {ticket.priority_name}
                  </ColourBadge>
                ),
              },
              {
                header: "About",
                render: (ticket) => ticket.location_name ?? ticket.project_name,
              },
              { header: "Team", render: (ticket) => ticket.team_name },
              {
                header: "Due",
                render: (ticket) => <TimeBadge times={ticket.times} />,
              },
              {
                header: "Raised",
                render: (ticket) => formatDateTime(ticket.created_at),
              },
            ]}
            rows={tickets.data.items}
            rowKey={(ticket) => ticket.id}
            emptyMessage="Every ticket is closed."
          />
          <Pagination
            page={tickets.data.page}
            pageSize={tickets.data.page_size}
            total={tickets.data.total}
            onChange={setPage}
          />
        </>
      )}
    </Panel>
  );
}
