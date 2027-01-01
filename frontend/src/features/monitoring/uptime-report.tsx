"use client";

import { ChoiceTabs } from "@/components/ui/choice-tabs";
import { Panel } from "@/components/ui/panel";
import { Select } from "@/components/ui/select";
import type { AnalyticsRange, ReportSort } from "@/lib/api/generated";
import { useAddressFilters } from "@/lib/use-address-filters";
import { useDebouncedValue } from "@/lib/use-debounced-value";

import { FilterBar } from "./filter-bar";
import { GroupList } from "./group-list";
import { LinkReport } from "./link-report";
import {
  NO_FILTERS,
  toLinkFilter,
  VIEWS,
  type MonitoringView,
} from "./monitoring-filters";
import { REPORT_RANGES } from "./ranges";

// These work for single links and for groups alike.
const SORTS: { value: ReportSort; label: string }[] = [
  { value: "uptime", label: "Lowest uptime first" },
  { value: "outages", label: "Most outages first" },
  { value: "latency", label: "Highest latency first" },
  { value: "loss", label: "Highest packet loss first" },
];

/** Compares links, projects, locations or ISPs over a time, the worst first. */
export function UptimeReport() {
  const { filters, setFilters, queryWith, page, setPage } = useAddressFilters({
    ...NO_FILTERS,
    range: "month",
    view: "link",
    sort: "uptime",
  });
  const view = filters.view as MonitoringView;
  const query = {
    ...toLinkFilter({ ...filters, search: useDebouncedValue(filters.search) }),
    range: filters.range as AnalyticsRange,
    sort: filters.sort as ReportSort,
    page,
  };
  return (
    <>
      <div className="flex flex-wrap gap-3">
        <ChoiceTabs
          label="Show"
          options={VIEWS}
          value={view}
          onChange={(view) => setFilters({ view })}
        />
        <ChoiceTabs
          label="Time"
          options={REPORT_RANGES}
          value={query.range}
          onChange={(range) => setFilters({ range })}
        />
      </div>
      <Panel>
        <FilterBar filters={filters} onChange={setFilters}>
          <Select
            aria-label="Order"
            className="sm:max-w-64"
            value={filters.sort}
            onChange={(event) => setFilters({ sort: event.target.value })}
          >
            {SORTS.map(({ value, label }) => (
              <option key={value} value={value}>
                {label}
              </option>
            ))}
          </Select>
        </FilterBar>
        {view === "link" ? (
          <LinkReport query={query} onPage={setPage} />
        ) : (
          <GroupList
            query={{ ...query, by: view }}
            hrefOf={({ id }) => `?${queryWith({ [view]: id, view: "link" })}`}
            onPage={setPage}
          />
        )}
      </Panel>
    </>
  );
}
