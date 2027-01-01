"use client";

import { DataTable, type Column } from "@/components/ui/data-table";
import { ErrorAlert } from "@/components/ui/error-alert";
import { FilterSelect } from "@/components/ui/filter-select";
import { Loading } from "@/components/ui/loading";
import { Pagination } from "@/components/ui/pagination";
import { Panel } from "@/components/ui/panel";
import { SearchInput } from "@/components/ui/search-input";
import { TextLink } from "@/components/ui/text-link";
import { useCurrentUser } from "@/features/auth/current-user-provider";
import { useTeams } from "@/features/teams/use-teams";
import type { Ticket } from "@/lib/api/generated";
import { formatDateTime } from "@/lib/format/date-time";
import { useDebouncedValue } from "@/lib/use-debounced-value";
import { useListFilters } from "@/lib/use-list-filters";

import { ColourBadge } from "./colour-badge";
import { TicketIcon } from "./ticket-icon";
import { useTicketOptions } from "./use-ticket-options";
import { useTickets } from "./use-tickets";

/** Entries of the status filter that stand for more than one status. */
const NOT_DONE = "not_done";
const DONE = "done";

const COLUMNS: Column<Ticket>[] = [
  {
    header: "Ticket",
    render: (ticket) => (
      <>
        <TextLink href={`/operations/tickets/${ticket.id}`}>
          {ticket.subject}
        </TextLink>
        <span className="text-ink-muted block text-sm">{ticket.code}</span>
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
    header: "Type",
    render: (ticket) => (
      <span className="inline-flex items-center gap-1.5">
        <TicketIcon name={ticket.type_icon} />
        {ticket.type_name}
      </span>
    ),
  },
  {
    header: "For",
    render: (ticket) => (
      <>
        {ticket.location_name ?? ticket.project_name}
        {ticket.location_name && (
          <span className="text-ink-muted block text-sm">
            {ticket.project_name}
          </span>
        )}
      </>
    ),
  },
  {
    header: "Team",
    render: (ticket) => (
      <>
        {ticket.team_name ?? "No team"}
        <span className="text-ink-muted block text-sm">
          {ticket.assignees.map((person) => person.full_name).join(", ") ||
            "Nobody yet"}
        </span>
      </>
    ),
  },
  { header: "Raised", render: (ticket) => formatDateTime(ticket.created_at) },
];

/** Turns the choice in the status filter into what the API understands. */
function statusQuery(choice: string) {
  if (choice === NOT_DONE) return { is_resolved: false };
  if (choice === DONE) return { is_resolved: true };
  return { status_id: choice || undefined };
}

/** Lists entries that have a name as choices of a filter. */
function choices(items: { id: string; name: string }[] | undefined) {
  return (items ?? []).map(({ id, name }) => ({ value: id, label: name }));
}

/** Every ticket, with search and filters. Starts with those that need work. */
export function TicketList() {
  const me = useCurrentUser().id;
  const options = useTicketOptions();
  const teams = useTeams();
  const { filters, setFilter, page, setPage } = useListFilters({
    search: "",
    status: NOT_DONE,
    type: "",
    priority: "",
    team: "",
    assignee: "",
  });
  const tickets = useTickets({
    search: useDebouncedValue(filters.search) || undefined,
    ...statusQuery(filters.status),
    type_id: filters.type || undefined,
    priority_id: filters.priority || undefined,
    team_id: filters.team || undefined,
    assignee_id: filters.assignee || undefined,
    page,
  });
  return (
    <Panel>
      <div className="flex flex-wrap gap-3">
        <SearchInput
          label="Search by number, subject, place or circuit"
          value={filters.search}
          onChange={(text) => setFilter("search", text)}
        />
        <FilterSelect
          label="Status"
          anyLabel="Any status"
          options={[
            { value: NOT_DONE, label: "Not done" },
            { value: DONE, label: "Done" },
            ...choices(options.data?.statuses),
          ]}
          value={filters.status}
          onChange={(status) => setFilter("status", status)}
        />
        <FilterSelect
          label="Type"
          anyLabel="All types"
          options={choices(options.data?.types)}
          value={filters.type}
          onChange={(type) => setFilter("type", type)}
        />
        <FilterSelect
          label="Priority"
          anyLabel="Any priority"
          options={choices(options.data?.priorities)}
          value={filters.priority}
          onChange={(priority) => setFilter("priority", priority)}
        />
        <FilterSelect
          label="Team"
          anyLabel="All teams"
          options={choices(teams.data)}
          value={filters.team}
          onChange={(team) => setFilter("team", team)}
        />
        <FilterSelect
          label="Assigned to"
          anyLabel="Assigned to anyone"
          options={[{ value: me, label: "Assigned to me" }]}
          value={filters.assignee}
          onChange={(assignee) => setFilter("assignee", assignee)}
        />
      </div>
      {tickets.isPending && <Loading />}
      <ErrorAlert error={tickets.error ?? options.error} />
      {tickets.data && (
        <>
          <DataTable
            caption="Tickets"
            columns={COLUMNS}
            rows={tickets.data.items}
            rowKey={(ticket) => ticket.id}
            emptyMessage="No tickets match."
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
