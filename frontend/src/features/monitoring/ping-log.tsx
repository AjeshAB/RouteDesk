"use client";

import { useState } from "react";

import { Checkbox } from "@/components/ui/checkbox";
import { DataTable } from "@/components/ui/data-table";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Pagination } from "@/components/ui/pagination";
import { Panel } from "@/components/ui/panel";
import { formatMs, formatLoss } from "@/lib/format/measurements";

import { formatCheckTime } from "./format-check-time";
import { RoundTrips } from "./round-trips";
import { useLinkChecks } from "./use-link-checks";

/** Every check of a link with every single ping, newest first. */
export function PingLog({ linkId }: { linkId: string }) {
  const [onlyLosses, setOnlyLosses] = useState(false);
  const [page, setPage] = useState(1);
  const checks = useLinkChecks(linkId, onlyLosses, page);
  return (
    <Panel
      title="Ping log"
      description="Every check of the last 30 days. Each one sends 10 pings."
    >
      <Checkbox
        label="Only checks with lost pings"
        isChecked={onlyLosses}
        onChange={(isChecked) => {
          setOnlyLosses(isChecked);
          setPage(1);
        }}
      />
      <ErrorAlert error={checks.error} />
      {checks.isPending && <Loading />}
      {checks.data && (
        <>
          <DataTable
            caption="Checks with every ping"
            columns={[
              {
                header: "Time",
                render: (check) => (
                  <span className="whitespace-nowrap">
                    {formatCheckTime(check.checked_at)}
                  </span>
                ),
              },
              { header: "Address", render: (check) => check.address },
              {
                header: "Answered",
                render: (check) => `${check.received} of ${check.sent}`,
              },
              {
                header: "Loss",
                render: (check) => formatLoss(check.loss_percent),
              },
              {
                header: "Average",
                render: (check) => (
                  <span className="whitespace-nowrap">
                    {formatMs(check.avg_ms)}
                  </span>
                ),
              },
              {
                header: "Jitter",
                render: (check) => (
                  <span className="whitespace-nowrap">
                    {formatMs(check.jitter_ms)}
                  </span>
                ),
              },
              {
                header: "Each ping, in ms",
                // Wide enough for one line, also on a phone.
                render: (check) => (
                  <div className="min-w-96">
                    <RoundTrips times={check.round_trips} />
                  </div>
                ),
              },
            ]}
            rows={checks.data.items}
            rowKey={(check) => check.checked_at}
            emptyMessage={onlyLosses ? "No ping was lost." : "No checks yet."}
          />
          <Pagination
            page={checks.data.page}
            pageSize={checks.data.page_size}
            total={checks.data.total}
            onChange={setPage}
          />
        </>
      )}
    </Panel>
  );
}
