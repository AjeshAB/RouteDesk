"use client";

import { CheckCheck } from "lucide-react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { FilterSelect } from "@/components/ui/filter-select";
import { Loading } from "@/components/ui/loading";
import { Pagination } from "@/components/ui/pagination";
import { Panel } from "@/components/ui/panel";
import { useListFilters } from "@/lib/use-list-filters";

import { AlertItem } from "./alert-item";
import { useAlerts } from "./use-alerts";
import { useReadAlerts } from "./use-read-alerts";

/** Everything you were told about, newest first. */
export function AlertList() {
  const { filters, setFilter, page, setPage } = useListFilters({
    state: "open",
  });
  const onlyOpen = filters.state === "open";
  const alerts = useAlerts({ only_open: onlyOpen, page });
  const read = useReadAlerts();
  return (
    <Panel>
      <div className="flex flex-wrap items-center justify-between gap-3">
        <FilterSelect
          label="Which alerts"
          anyLabel="All alerts"
          options={[{ value: "open", label: "Still going on" }]}
          value={filters.state}
          onChange={(state) => setFilter("state", state)}
        />
        {(alerts.data?.unread ?? 0) > 0 && (
          <Button
            icon={CheckCheck}
            isBusy={read.isPending}
            onClick={() => read.mutate()}
          >
            Mark all as seen
          </Button>
        )}
      </div>
      <ErrorAlert error={alerts.error ?? read.error} />
      {alerts.isPending && <Loading />}
      {alerts.data && (
        <>
          {alerts.data.items.length === 0 && (
            <p className="text-ink-muted">
              {onlyOpen ? "Nothing needs attention." : "No alerts yet."}
            </p>
          )}
          <ul>
            {alerts.data.items.map((alert) => (
              <AlertItem key={alert.id} alert={alert} />
            ))}
          </ul>
          <Pagination
            page={alerts.data.page}
            pageSize={alerts.data.page_size}
            total={alerts.data.total}
            onChange={setPage}
          />
        </>
      )}
    </Panel>
  );
}
