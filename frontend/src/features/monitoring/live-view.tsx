"use client";

import { Panel } from "@/components/ui/panel";
import { SearchInput } from "@/components/ui/search-input";
import type { MonitoringStatus } from "@/lib/api/generated";
import { useDebouncedValue } from "@/lib/use-debounced-value";
import { useListFilters } from "@/lib/use-list-filters";

import { LiveLinks } from "./live-links";
import { StatusTabs } from "./status-tabs";
import { StoppedNotice } from "./stopped-notice";
import { useMonitorSummary } from "./use-monitor-summary";

/** All links with their live status, those with problems first. */
export function LiveView() {
  const summary = useMonitorSummary();
  const { filters, setFilter, page, setPage } = useListFilters({
    search: "",
    status: "",
  });
  return (
    <>
      <StoppedNotice summary={summary.data} />
      <StatusTabs
        summary={summary.data}
        value={filters.status as MonitoringStatus | ""}
        onChange={(status) => setFilter("status", status)}
      />
      <Panel>
        <div className="flex flex-wrap gap-3">
          <SearchInput
            label="Search by ISP, location, circuit or IP"
            value={filters.search}
            onChange={(text) => setFilter("search", text)}
          />
        </div>
        <LiveLinks
          query={{
            search: useDebouncedValue(filters.search) || undefined,
            status: (filters.status as MonitoringStatus) || undefined,
            page,
          }}
          onPage={setPage}
        />
      </Panel>
    </>
  );
}
