"use client";

import { Checkbox } from "@/components/ui/checkbox";
import { DateRangeFilter } from "@/components/ui/date-range-filter";
import { ErrorAlert } from "@/components/ui/error-alert";
import { FilterSelect } from "@/components/ui/filter-select";
import { Loading } from "@/components/ui/loading";
import { Pagination } from "@/components/ui/pagination";
import { Panel } from "@/components/ui/panel";
import { SearchInput } from "@/components/ui/search-input";
import { IspFilter } from "@/features/isps/isp-filter";
import { ListOptionFilter } from "@/features/lists/list-option-filter";
import type { IspPaymentStatus } from "@/lib/api/generated";
import { useAddressFilters } from "@/lib/use-address-filters";
import { useDebouncedValue } from "@/lib/use-debounced-value";

import { PAYMENT_STATUSES } from "./payment-status";
import { PaymentTable } from "./payment-table";
import { useIspPayments } from "./use-isp-payments";

/** What ISPs were paid, newest first. */
export function PaidTab() {
  const { filters, setFilters, page, setPage } = useAddressFilters({
    search: "",
    isp: "",
    type: "",
    status: "",
    from: "",
    to: "",
    bill: "",
  });
  const payments = useIspPayments({
    search: useDebouncedValue(filters.search) || undefined,
    isp_id: filters.isp || undefined,
    type_id: filters.type || undefined,
    status: (filters.status as IspPaymentStatus) || undefined,
    from: filters.from || undefined,
    to: filters.to || undefined,
    is_bill_missing: filters.bill === "missing" || undefined,
    page,
  });
  const isFiltered = Object.values(filters).some((value) => value !== "");
  return (
    <Panel>
      <div className="flex flex-wrap gap-3">
        <SearchInput
          label="Search by reference, invoice number, ISP or place"
          value={filters.search}
          onChange={(search) => setFilters({ search })}
        />
        <IspFilter
          value={filters.isp}
          onChange={(isp) => setFilters({ isp })}
        />
        <ListOptionFilter
          list="charge_type"
          label="Type"
          anyLabel="Any type"
          value={filters.type}
          onChange={(type) => setFilters({ type })}
        />
        <FilterSelect
          label="Status"
          anyLabel="Any status"
          options={Object.entries(PAYMENT_STATUSES).map(
            ([value, { label }]) => ({ value, label }),
          )}
          value={filters.status}
          onChange={(status) => setFilters({ status })}
        />
      </div>
      <div className="flex flex-wrap items-center gap-x-6 gap-y-3">
        <DateRangeFilter
          from={filters.from}
          to={filters.to}
          onChange={setFilters}
        />
        <Checkbox
          label="ISP's invoice is missing"
          isChecked={filters.bill === "missing"}
          onChange={(isChecked) =>
            setFilters({ bill: isChecked ? "missing" : "" })
          }
        />
      </div>
      {payments.isPending && <Loading />}
      <ErrorAlert error={payments.error} />
      {payments.data && (
        <>
          <PaymentTable
            payments={payments.data.items}
            emptyMessage={
              isFiltered ? "No payments match." : "No payments yet."
            }
          />
          <Pagination
            page={payments.data.page}
            pageSize={payments.data.page_size}
            total={payments.data.total}
            onChange={setPage}
          />
        </>
      )}
    </Panel>
  );
}
