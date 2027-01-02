"use client";

import { TicketPlus } from "lucide-react";

import { ButtonLink } from "@/components/ui/button";
import { DataTable } from "@/components/ui/data-table";
import { ErrorAlert } from "@/components/ui/error-alert";
import { FilterSelect } from "@/components/ui/filter-select";
import { Loading } from "@/components/ui/loading";
import { Pagination } from "@/components/ui/pagination";
import { Panel } from "@/components/ui/panel";
import { SearchInput } from "@/components/ui/search-input";
import { TextLink } from "@/components/ui/text-link";
import { useCan } from "@/features/auth/current-user-provider";
import { placeInput, type PlaceKey } from "@/features/tickets/place";
import type { CustomerTicket, StatusGroup } from "@/lib/api/generated";
import { formatDateTime } from "@/lib/format/date-time";
import { useDebouncedValue } from "@/lib/use-debounced-value";
import { useListFilters } from "@/lib/use-list-filters";

import { CUSTOMER_STATUS_GROUPS } from "./customer-status-groups";
import { CustomerTicketStatus } from "./customer-ticket-status";
import { useCustomerTickets } from "./use-customer-tickets";

interface CustomerTicketListProps {
  title?: string;
  /** Shows only the tickets about this link or location. */
  place?: PlaceKey;
}

/** The customer's own tickets, with search and a filter. */
export function CustomerTicketList({ title, place }: CustomerTicketListProps) {
  const canCreate = useCan("tickets.create");
  const { filters, setFilter, page, setPage } = useListFilters({
    search: "",
    group: "",
  });
  const { link_id, location_id } = placeInput(place ?? null);
  const tickets = useCustomerTickets({
    search: useDebouncedValue(filters.search) || undefined,
    group: (filters.group as StatusGroup) || undefined,
    link_id: link_id ?? undefined,
    location_id: location_id ?? undefined,
    page,
  });
  return (
    <Panel
      title={title}
      actions={
        place &&
        canCreate && (
          <ButtonLink
            icon={TicketPlus}
            href={`/customer/tickets/new?${place.kind}=${place.id}`}
          >
            Raise ticket
          </ButtonLink>
        )
      }
    >
      <div className="flex flex-wrap gap-3">
        {/* One place only has a few tickets, so nothing to search. */}
        {!place && (
          <SearchInput
            label="Search by number, subject or location"
            value={filters.search}
            onChange={(text) => setFilter("search", text)}
          />
        )}
        <FilterSelect
          label="Status"
          anyLabel="Any status"
          options={CUSTOMER_STATUS_GROUPS}
          value={filters.group}
          onChange={(group) => setFilter("group", group)}
        />
      </div>
      {tickets.isPending && <Loading />}
      <ErrorAlert error={tickets.error} />
      {tickets.data && (
        <>
          <DataTable
            caption="Tickets"
            columns={[
              {
                header: "Ticket",
                render: (ticket) => (
                  <>
                    <TextLink href={`/customer/tickets/${ticket.id}`}>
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
                render: (ticket) => <CustomerTicketStatus ticket={ticket} />,
              },
              ...(place
                ? []
                : [
                    {
                      header: "About",
                      render: (ticket: CustomerTicket) =>
                        ticket.location_name ?? ticket.project_name,
                    },
                  ]),
              {
                header: "Raised",
                render: (ticket) => formatDateTime(ticket.created_at),
              },
              {
                header: "Last news",
                render: (ticket) => formatDateTime(ticket.updated_at),
              },
            ]}
            rows={tickets.data.items}
            rowKey={(ticket) => ticket.id}
            emptyMessage={
              filters.search || filters.group
                ? "No tickets match."
                : "No tickets yet."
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
