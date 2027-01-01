"use client";

import { ButtonLink } from "@/components/ui/button";
import { DataTable } from "@/components/ui/data-table";
import { ErrorAlert } from "@/components/ui/error-alert";
import { FilterSelect } from "@/components/ui/filter-select";
import { Loading } from "@/components/ui/loading";
import { Pagination } from "@/components/ui/pagination";
import { Panel } from "@/components/ui/panel";
import { TextLink } from "@/components/ui/text-link";
import { useCan } from "@/features/auth/current-user-provider";
import { STATUS_GROUPS } from "@/features/ticket-settings/status-groups";
import { formatDateTime } from "@/lib/format/date-time";
import { useListFilters } from "@/lib/use-list-filters";

import { ColourBadge } from "./colour-badge";
import { placeInput, type PlaceKey } from "./place";
import { useTicketSearch } from "./use-ticket-search";

const GROUPS = Object.entries(STATUS_GROUPS).map(([value, { label }]) => ({
  value,
  label,
}));

/** The tickets about a link, location or project, for staff. */
export function TicketsPanel({ place }: { place: PlaceKey }) {
  const canCreate = useCan("tickets.create");
  const { filters, setFilter, page, setPage } = useListFilters({ group: "" });
  const tickets = useTicketSearch({
    query: {
      conditions: filters.group
        ? [
            {
              field: "status_group",
              operator: "is_any_of",
              values: [filters.group],
            },
          ]
        : [],
    },
    place: placeInput(place),
    page,
    page_size: 10,
  });
  return (
    <Panel
      title="Tickets"
      actions={
        canCreate && (
          <ButtonLink
            href={`/operations/tickets/new?${place.kind}=${place.id}`}
          >
            Raise ticket
          </ButtonLink>
        )
      }
    >
      <div className="flex">
        <FilterSelect
          label="Status"
          anyLabel="Any status"
          options={GROUPS}
          value={filters.group}
          onChange={(group) => setFilter("group", group)}
        />
      </div>
      <ErrorAlert error={tickets.error} />
      {tickets.isPending && <Loading />}
      {tickets.data && (
        <>
          <DataTable
            caption="Tickets"
            columns={[
              {
                header: "Ticket",
                render: (ticket) => (
                  <>
                    <TextLink href={`/operations/tickets/${ticket.id}`}>
                      {ticket.subject}
                    </TextLink>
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
              { header: "Team", render: (ticket) => ticket.team_name },
              {
                header: "Raised",
                render: (ticket) => formatDateTime(ticket.created_at),
              },
            ]}
            rows={tickets.data.items}
            rowKey={(ticket) => ticket.id}
            emptyMessage={
              filters.group ? "No tickets match." : "No tickets yet."
            }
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
