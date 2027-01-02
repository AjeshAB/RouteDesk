"use client";

import { ChevronDown } from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { DataTable } from "@/components/ui/data-table";
import type { StatusPeriod } from "@/lib/api/generated";
import { formatDateTime } from "@/lib/format/date-time";
import { formatDuration } from "@/lib/format/duration";

import { StatusBadge } from "./status-badge";

/** Rows shown before somebody asks for more. */
const FIRST_ROWS = 10;

/** Every time the link was down or weak, newest first. */
export function OutageTable({ periods }: { periods: StatusPeriod[] }) {
  const [showsAll, setShowsAll] = useState(false);
  const problems = periods.filter(({ status }) => status !== "up").reverse();
  const rows = showsAll ? problems : problems.slice(0, FIRST_ROWS);
  return (
    <>
      <DataTable
        caption="Times the link was down or weak"
        columns={[
          {
            header: "Status",
            render: (period) => <StatusBadge status={period.status} />,
          },
          {
            header: "From",
            render: (period) => formatDateTime(period.started_at),
          },
          {
            header: "Until",
            render: (period) =>
              period.ended_at
                ? formatDateTime(period.ended_at)
                : "Still going on",
          },
          {
            header: "Lasted",
            render: (period) => formatDuration(period.seconds),
          },
        ]}
        rows={rows}
        rowKey={(period) => `${period.started_at}:${period.status}`}
        emptyMessage="The link was never down or weak in this time."
      />
      {problems.length > rows.length && (
        <Button
          icon={ChevronDown}
          className="self-center"
          onClick={() => setShowsAll(true)}
        >
          Show all {problems.length}
        </Button>
      )}
    </>
  );
}
