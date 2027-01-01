"use client";

import { DataTable, type Column } from "@/components/ui/data-table";
import { ErrorAlert } from "@/components/ui/error-alert";
import { FilterSelect } from "@/components/ui/filter-select";
import { Loading } from "@/components/ui/loading";
import { Pagination } from "@/components/ui/pagination";
import { Panel } from "@/components/ui/panel";
import { SearchInput } from "@/components/ui/search-input";
import { TextLink } from "@/components/ui/text-link";
import { IspFilter } from "@/features/isps/isp-filter";
import type { IspRefund, IspRefundStatus } from "@/lib/api/generated";
import { formatDate } from "@/lib/format/date";
import { formatMoney } from "@/lib/format/money";
import { useAddressFilters } from "@/lib/use-address-filters";
import { useDebouncedValue } from "@/lib/use-debounced-value";

import { REFUND_STATUSES, RefundStatusBadge } from "./refund-status";
import { useIspRefunds } from "./use-isp-refunds";

const COLUMNS: Column<IspRefund>[] = [
  {
    header: "Asked for on",
    render: (refund) => (
      <TextLink href={`/operations/isp-payments/${refund.payment_id}`}>
        {formatDate(refund.requested_on)}
      </TextLink>
    ),
  },
  { header: "ISP", render: (refund) => refund.isp_name ?? "No ISP" },
  {
    header: "For",
    render: (refund) => (
      <>
        {refund.description}
        <span className="text-ink-muted block text-sm">{refund.place}</span>
      </>
    ),
  },
  { header: "Reason", render: (refund) => refund.reason },
  {
    header: "Amount",
    render: (refund) => formatMoney(refund.amount, refund.currency),
  },
  {
    header: "Status",
    render: (refund) => (
      <>
        <RefundStatusBadge status={refund.status} />
        {refund.settled_on && (
          <span className="text-ink-muted block text-sm">
            {formatDate(refund.settled_on)}
          </span>
        )}
      </>
    ),
  },
];

/** Money that ISPs were asked to pay back. */
export function RefundsTab() {
  const { filters, setFilters, page, setPage } = useAddressFilters({
    search: "",
    isp: "",
    status: "",
  });
  const refunds = useIspRefunds({
    search: useDebouncedValue(filters.search) || undefined,
    isp_id: filters.isp || undefined,
    status: (filters.status as IspRefundStatus) || undefined,
    page,
  });
  const isFiltered = Object.values(filters).some((value) => value !== "");
  return (
    <Panel>
      <div className="flex flex-wrap gap-3">
        <SearchInput
          label="Search by reason, reference, ISP or place"
          value={filters.search}
          onChange={(search) => setFilters({ search })}
        />
        <IspFilter
          value={filters.isp}
          onChange={(isp) => setFilters({ isp })}
        />
        <FilterSelect
          label="Status"
          anyLabel="Any status"
          options={Object.entries(REFUND_STATUSES).map(
            ([value, { label }]) => ({ value, label }),
          )}
          value={filters.status}
          onChange={(status) => setFilters({ status })}
        />
      </div>
      {refunds.isPending && <Loading />}
      <ErrorAlert error={refunds.error} />
      {refunds.data && (
        <>
          <DataTable
            caption="Refunds from ISPs"
            columns={COLUMNS}
            rows={refunds.data.items}
            rowKey={(refund) => refund.id}
            emptyMessage={
              isFiltered
                ? "No refunds match."
                : "No refunds yet. Ask for one on the page of a payment."
            }
          />
          <Pagination
            page={refunds.data.page}
            pageSize={refunds.data.page_size}
            total={refunds.data.total}
            onChange={setPage}
          />
        </>
      )}
    </Panel>
  );
}
