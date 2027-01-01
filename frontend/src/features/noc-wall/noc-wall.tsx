"use client";

import { useRef } from "react";

import { Alert } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import { Select } from "@/components/ui/select";
import { FilterBar } from "@/features/monitoring/filter-bar";
import { StoppedNotice } from "@/features/monitoring/stopped-notice";
import { formatDateTime } from "@/lib/format/date-time";
import { useAddressFilters } from "@/lib/use-address-filters";
import { useDebouncedValue } from "@/lib/use-debounced-value";

import { SavedFilters } from "./saved-filters";
import { useFullScreen } from "./use-full-screen";
import { useNocWall } from "./use-noc-wall";
import { useWallFilterChoices } from "./use-wall-filter-choices";
import { WallCounts } from "./wall-counts";
import {
  NO_WALL_FILTERS,
  toWallQuery,
  WALL_SORTS,
  WALL_STATUSES,
} from "./wall-filters";
import { WallTile } from "./wall-tile";

/**
 * One board of the links that are down or weak across all projects, made for a
 * screen on the wall. The filters stay in the address, so a screen can be set
 * up once with a bookmark, and can be saved under a name.
 */
export function NocWall() {
  const { filters, setFilters } = useAddressFilters(NO_WALL_FILTERS);
  const query = toWallQuery({
    ...filters,
    search: useDebouncedValue(filters.search),
  });
  const wall = useNocWall(query);
  const choices = useWallFilterChoices();
  const board = useRef<HTMLDivElement>(null);
  const screen = useFullScreen(board);
  const data = wall.data;
  // Every tile counts from the moment the board was loaded.
  const now = wall.dataUpdatedAt;
  return (
    <div
      ref={board}
      className={
        screen.isFull
          ? "bg-ground flex flex-col gap-4 overflow-y-auto p-6"
          : "flex flex-col gap-4"
      }
    >
      {!screen.isFull && (
        <Panel>
          <SavedFilters filters={filters} onChange={setFilters} />
          <FilterBar
            filters={filters}
            onChange={(changes) => setFilters(changes)}
            choices={choices}
          >
            <Select
              aria-label="Problems"
              className="sm:max-w-48"
              value={filters.status}
              onChange={(event) => setFilters({ status: event.target.value })}
            >
              {WALL_STATUSES.map(({ value, label }) => (
                <option key={value} value={value}>
                  {label}
                </option>
              ))}
            </Select>
            <Select
              aria-label="Order"
              className="sm:max-w-64"
              value={filters.sort || "longest"}
              onChange={(event) => setFilters({ sort: event.target.value })}
            >
              {WALL_SORTS.map(({ value, label }) => (
                <option key={value} value={value}>
                  {label}
                </option>
              ))}
            </Select>
          </FilterBar>
        </Panel>
      )}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <p className="text-ink-muted">
          {data?.last_checked_at
            ? `Latest check ${formatDateTime(data.last_checked_at)}. Refreshes by itself.`
            : "Refreshes by itself."}
        </p>
        {screen.isPossible && (
          <Button onClick={screen.toggle}>
            {screen.isFull ? "Leave full screen" : "Full screen"}
          </Button>
        )}
      </div>
      <StoppedNotice summary={data} />
      <ErrorAlert error={wall.error} />
      <WallCounts wall={data} />
      {wall.isPending && <Loading />}
      {data && data.links.length === 0 && (
        <Alert tone="good">
          {data.down + data.weak === 0
            ? "Every monitored link works."
            : "No link matches these filters."}
        </Alert>
      )}
      {data && data.links.length > 0 && (
        <ul
          aria-label="Links with problems"
          className="grid grid-cols-1 gap-3 md:grid-cols-2 xl:grid-cols-3 2xl:grid-cols-4"
        >
          {data.links.map((entry) => (
            <li key={entry.link.link_id} className="min-w-0">
              <WallTile entry={entry} now={now} />
            </li>
          ))}
        </ul>
      )}
      {data?.is_cut && (
        <Alert tone="warn">
          The wall shows the first {data.links.length} links. Narrow it down
          with the filters to see the rest.
        </Alert>
      )}
    </div>
  );
}
