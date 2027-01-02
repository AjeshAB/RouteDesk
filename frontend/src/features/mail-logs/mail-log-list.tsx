"use client";

import { useState } from "react";

import { ChoiceTabs } from "@/components/ui/choice-tabs";
import { DataTable, type Column } from "@/components/ui/data-table";
import { DateRangeFilter } from "@/components/ui/date-range-filter";
import { ErrorAlert } from "@/components/ui/error-alert";
import { FilterSelect } from "@/components/ui/filter-select";
import { Loading } from "@/components/ui/loading";
import { Pagination } from "@/components/ui/pagination";
import { Panel } from "@/components/ui/panel";
import { SearchInput } from "@/components/ui/search-input";
import { TicketLink } from "@/features/tickets/ticket-link";
import type {
  MailDirection,
  MailKind,
  MailLog,
  MailLogStatus,
} from "@/lib/api/generated";
import { formatDateTime } from "@/lib/format/date-time";
import { useAddressFilters } from "@/lib/use-address-filters";
import { useDebouncedValue } from "@/lib/use-debounced-value";

import { MailDirectionIcon } from "./mail-direction-icon";
import { MailLogDetail } from "./mail-log-detail";
import {
  DIRECTION_TABS,
  KIND_OPTIONS,
  MAIL_KINDS,
  STATUS_OPTIONS,
  describeRecipient,
  describeSender,
} from "./mail-log-labels";
import { MailStatusBadge } from "./mail-status-badge";
import { useMailLogs } from "./use-mail-logs";

const NO_FILTERS = {
  direction: "",
  search: "",
  kind: "",
  status: "",
  from: "",
  to: "",
};

/** Every email that was sent or read, with filters and a closer look at each. */
export function MailLogList() {
  const { filters, setFilters, page, setPage } = useAddressFilters(NO_FILTERS);
  const [openId, setOpenId] = useState<string | null>(null);
  const logs = useMailLogs({
    search: useDebouncedValue(filters.search) || undefined,
    direction: (filters.direction || undefined) as MailDirection | undefined,
    kind: (filters.kind || undefined) as MailKind | undefined,
    status: (filters.status || undefined) as MailLogStatus | undefined,
    from: filters.from || undefined,
    to: filters.to || undefined,
    page,
  });
  const isFiltered = Object.values(filters).some((value) => value !== "");

  const columns: Column<MailLog>[] = [
    {
      header: "Subject",
      render: (log) => (
        <span className="flex items-start gap-2">
          <MailDirectionIcon direction={log.direction} />
          <button
            type="button"
            onClick={() => setOpenId(log.id)}
            className="text-left font-semibold break-words underline-offset-4 hover:underline"
          >
            {log.subject || "No subject"}
          </button>
        </span>
      ),
    },
    {
      header: "From and to",
      render: (log) => (
        <>
          <span className="block break-words">{describeSender(log)}</span>
          <span className="text-ink-muted block text-sm break-words">
            to {describeRecipient(log)}
          </span>
        </>
      ),
    },
    {
      header: "Kind",
      render: (log) => (
        <>
          {MAIL_KINDS[log.kind]}
          {log.ticket_id && (
            <span className="block text-sm">
              <TicketLink id={log.ticket_id}>
                {log.ticket_code ?? "Ticket"}
              </TicketLink>
            </span>
          )}
        </>
      ),
    },
    {
      header: "Status",
      render: (log) => (
        <>
          <MailStatusBadge status={log.status} />
          {log.direction === "sent" && log.tries > 1 && (
            <span className="text-ink-muted block text-sm">
              {log.tries} tries
            </span>
          )}
        </>
      ),
    },
    { header: "Time", render: (log) => formatDateTime(log.created_at) },
  ];

  return (
    <>
      <ChoiceTabs
        label="Show"
        options={DIRECTION_TABS}
        value={filters.direction as "" | MailDirection}
        onChange={(direction) => setFilters({ direction })}
      />
      <Panel>
        <div className="flex flex-wrap items-center gap-3">
          <SearchInput
            label="Search by address, subject or ticket"
            value={filters.search}
            onChange={(search) => setFilters({ search })}
          />
          <FilterSelect
            label="Kind"
            anyLabel="Any kind"
            options={KIND_OPTIONS}
            value={filters.kind}
            onChange={(kind) => setFilters({ kind })}
          />
          <FilterSelect
            label="Status"
            anyLabel="Any status"
            options={STATUS_OPTIONS}
            value={filters.status}
            onChange={(status) => setFilters({ status })}
          />
          <DateRangeFilter
            from={filters.from}
            to={filters.to}
            onChange={setFilters}
          />
        </div>
        {logs.isPending && <Loading />}
        <ErrorAlert error={logs.error} />
        {logs.data && (
          <>
            <DataTable
              caption="Mail log"
              columns={columns}
              rows={logs.data.items}
              rowKey={(log) => log.id}
              emptyMessage={
                isFiltered
                  ? "No emails match."
                  : "No emails have been sent or read yet."
              }
            />
            <Pagination
              page={logs.data.page}
              pageSize={logs.data.page_size}
              total={logs.data.total}
              onChange={setPage}
            />
          </>
        )}
      </Panel>
      {openId && <MailLogDetail id={openId} onClose={() => setOpenId(null)} />}
    </>
  );
}
