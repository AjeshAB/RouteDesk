"use client";

import { ChoiceTabs } from "@/components/ui/choice-tabs";
import { Panel } from "@/components/ui/panel";
import { Select } from "@/components/ui/select";
import type {
  GroupSort,
  LiveSort,
  MonitoringStatus,
} from "@/lib/api/generated";
import { useAddressFilters } from "@/lib/use-address-filters";
import { useDebouncedValue } from "@/lib/use-debounced-value";

import { FilterBar } from "./filter-bar";
import { GroupList } from "./group-list";
import { LiveLinks } from "./live-links";
import {
  NO_FILTERS,
  toLinkFilter,
  VIEWS,
  type MonitoringView,
} from "./monitoring-filters";
import { StatusTabs } from "./status-tabs";
import { StoppedNotice } from "./stopped-notice";
import { useMonitorSummary } from "./use-monitor-summary";

const LINK_SORTS: { value: LiveSort; label: string }[] = [
  { value: "problems", label: "Problems first" },
  { value: "duration", label: "Longest in its status first" },
  { value: "latency", label: "Highest latency first" },
  { value: "loss", label: "Highest packet loss first" },
  { value: "name", label: "By project and location" },
];

const GROUP_SORTS: { value: GroupSort; label: string }[] = [
  { value: "problems", label: "Problems first" },
  { value: "uptime", label: "Lowest uptime first" },
  { value: "latency", label: "Highest latency first" },
  { value: "loss", label: "Highest packet loss first" },
  { value: "name", label: "By name" },
];

/** Links with their live status, one by one or added up by project and the like. */
export function LiveView() {
  const { filters, setFilters, queryWith, page, setPage } = useAddressFilters({
    ...NO_FILTERS,
    status: "",
    view: "link",
    sort: "problems",
  });
  const view = filters.view as MonitoringView;
  const sorts = view === "link" ? LINK_SORTS : GROUP_SORTS;
  const filter = toLinkFilter({
    ...filters,
    search: useDebouncedValue(filters.search),
  });
  const status = (filters.status as MonitoringStatus) || undefined;
  const summary = useMonitorSummary(filter);
  return (
    <>
      <StoppedNotice summary={summary.data} />
      <StatusTabs
        summary={summary.data}
        value={filters.status as MonitoringStatus | ""}
        onChange={(status) => setFilters({ status })}
      />
      <ChoiceTabs
        label="Show"
        options={VIEWS}
        value={view}
        onChange={(view) => setFilters({ view, sort: "problems" })}
      />
      <Panel>
        <FilterBar filters={filters} onChange={setFilters}>
          <Select
            aria-label="Order"
            className="sm:max-w-64"
            value={filters.sort}
            onChange={(event) => setFilters({ sort: event.target.value })}
          >
            {sorts.map(({ value, label }) => (
              <option key={value} value={value}>
                {label}
              </option>
            ))}
          </Select>
        </FilterBar>
        {view === "link" ? (
          <LiveLinks
            query={{ ...filter, status, sort: filters.sort as LiveSort, page }}
            onPage={setPage}
          />
        ) : (
          <GroupList
            query={{
              ...filter,
              status,
              by: view,
              range: "day",
              sort: filters.sort as GroupSort,
              page,
            }}
            hrefOf={({ id }) =>
              `?${queryWith({ [view]: id, view: "link", sort: "problems" })}`
            }
            onPage={setPage}
          />
        )}
      </Panel>
    </>
  );
}
