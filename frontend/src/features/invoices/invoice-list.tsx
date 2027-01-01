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
import { usePortalPath } from "@/features/auth/use-portal-path";
import type { Invoice, InvoiceKind, InvoiceStatus } from "@/lib/api/generated";
import { formatDate } from "@/lib/format/date";
import { formatMoney } from "@/lib/format/money";
import { useDebouncedValue } from "@/lib/use-debounced-value";
import { useListFilters } from "@/lib/use-list-filters";

import { InvoiceStatusBadge, STATUSES } from "./invoice-status";
import { useInvoices } from "./use-invoices";

interface InvoiceListProps {
  title?: string;
  /** Shows only the invoices of this project. */
  projectId?: string;
}

/** Invoices and credit notes, with search and filters. */
export function InvoiceList({ title, projectId }: InvoiceListProps) {
  const portalPath = usePortalPath();
  const isStaff = useCurrentUser().portal === "operations";
  const { filters, setFilter, page, setPage } = useListFilters({
    search: "",
    status: "",
    kind: "",
  });
  const invoices = useInvoices({
    search: useDebouncedValue(filters.search) || undefined,
    status: (filters.status as InvoiceStatus) || undefined,
    kind: (filters.kind as InvoiceKind) || undefined,
    project_id: projectId,
    page,
  });
  const columns: Column<Invoice>[] = [
    {
      header: "Number",
      render: (invoice) => (
        <>
          <TextLink href={portalPath(`/invoices/${invoice.id}`)}>
            {invoice.number ?? "Draft"}
          </TextLink>
          {invoice.kind === "credit_note" && (
            <span className="text-ink-muted block text-sm">Credit note</span>
          )}
        </>
      ),
    },
    {
      header: "Customer",
      render: (invoice) => (
        <>
          {invoice.buyer_name}
          {!projectId && (
            <span className="text-ink-muted block text-sm">
              {invoice.project_name}
            </span>
          )}
        </>
      ),
    },
    {
      header: "Date",
      render: (invoice) =>
        invoice.issued_on ? formatDate(invoice.issued_on) : "Not issued",
    },
    {
      header: "Pay by",
      render: (invoice) => invoice.due_on && formatDate(invoice.due_on),
    },
    {
      header: "Total",
      render: (invoice) =>
        formatMoney(
          invoice.kind === "credit_note" ? -invoice.total : invoice.total,
          invoice.currency,
        ),
    },
    {
      header: "Left to pay",
      render: (invoice) =>
        invoice.kind === "invoice" &&
        invoice.status !== "draft" &&
        formatMoney(invoice.open, invoice.currency),
    },
    {
      header: "Status",
      render: (invoice) => <InvoiceStatusBadge invoice={invoice} />,
    },
  ];
  const statuses = Object.entries(STATUSES)
    // Customers are never shown drafts.
    .filter(([value]) => isStaff || value !== "draft")
    .map(([value, { label }]) => ({ value, label }));
  const isFiltered = Object.values(filters).some((value) => value !== "");
  return (
    <Panel title={title}>
      <div className="flex flex-wrap gap-3">
        <SearchInput
          label="Search by number, customer or project"
          value={filters.search}
          onChange={(text) => setFilter("search", text)}
        />
        <FilterSelect
          label="Status"
          anyLabel="Any status"
          options={statuses}
          value={filters.status}
          onChange={(status) => setFilter("status", status)}
        />
        <FilterSelect
          label="Kind"
          anyLabel="Any kind"
          options={[
            { value: "invoice", label: "Invoices" },
            { value: "credit_note", label: "Credit notes" },
          ]}
          value={filters.kind}
          onChange={(kind) => setFilter("kind", kind)}
        />
      </div>
      {invoices.isPending && <Loading />}
      <ErrorAlert error={invoices.error} />
      {invoices.data && (
        <>
          <DataTable
            caption="Invoices"
            columns={columns}
            rows={invoices.data.items}
            rowKey={(invoice) => invoice.id}
            emptyMessage={
              isFiltered ? "No invoices match." : "No invoices yet."
            }
          />
          <Pagination
            page={invoices.data.page}
            pageSize={invoices.data.page_size}
            total={invoices.data.total}
            onChange={setPage}
          />
        </>
      )}
    </Panel>
  );
}
