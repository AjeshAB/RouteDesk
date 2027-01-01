"use client";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Pagination } from "@/components/ui/pagination";
import { Panel } from "@/components/ui/panel";
import { SearchInput } from "@/components/ui/search-input";
import { Select } from "@/components/ui/select";
import { StatTile } from "@/components/ui/stat-tile";
import { IspFilter } from "@/features/isps/isp-filter";
import { ListOptionFilter } from "@/features/lists/list-option-filter";
import { formatMoney } from "@/lib/format/money";
import { plural } from "@/lib/format/plural";
import { useAddressFilters } from "@/lib/use-address-filters";
import { useDebouncedValue } from "@/lib/use-debounced-value";

import { DueTable } from "./due-table";
import { useIspDues } from "./use-isp-dues";

/** How far to look ahead, in days. -1 means only what is late. */
const TIMES = [
  { value: "-1", label: "Late only" },
  { value: "7", label: "Late and next 7 days" },
  { value: "30", label: "Late and next 30 days" },
  { value: "90", label: "Late and next 90 days" },
  { value: "365", label: "Late and next year" },
];

/** What ISPs have to be paid, late ones first. */
export function DueTab() {
  const { filters, setFilters, page, setPage } = useAddressFilters({
    search: "",
    isp: "",
    type: "",
    days: "30",
  });
  const dues = useIspDues({
    search: useDebouncedValue(filters.search) || undefined,
    isp_id: filters.isp || undefined,
    type_id: filters.type || undefined,
    days: Number(filters.days),
    page,
    // A bill of an ISP can cover many links, which are ticked on one page.
    page_size: 50,
  });
  return (
    <Panel>
      {dues.data && dues.data.totals.length > 0 && (
        <dl className="grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
          {dues.data.totals.flatMap((total) => [
            <StatTile
              key={`${total.currency} late`}
              label="Late"
              value={formatMoney(total.overdue, total.currency)}
              note={plural(total.overdue_count, "payment")}
            />,
            filters.days !== "-1" && (
              <StatTile
                key={`${total.currency} coming`}
                label="Coming up"
                value={formatMoney(total.coming, total.currency)}
                note={plural(total.coming_count, "payment")}
              />
            ),
          ])}
        </dl>
      )}
      <div className="flex flex-wrap gap-3">
        <SearchInput
          label="Search by ISP, project, location or link"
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
        <Select
          aria-label="Time"
          className="sm:max-w-60"
          value={filters.days}
          onChange={(event) => setFilters({ days: event.target.value })}
        >
          {TIMES.map(({ value, label }) => (
            <option key={value} value={value}>
              {label}
            </option>
          ))}
        </Select>
      </div>
      {dues.isPending && <Loading />}
      <ErrorAlert error={dues.error} />
      {dues.data && (
        <>
          <DueTable
            dues={dues.data.items}
            emptyMessage="Nothing has to be paid. Costs are entered under Prices on a link, location or project."
          />
          <Pagination
            page={dues.data.page}
            pageSize={dues.data.page_size}
            total={dues.data.total}
            onChange={setPage}
          />
        </>
      )}
    </Panel>
  );
}
