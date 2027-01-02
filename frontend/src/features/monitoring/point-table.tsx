"use client";

import { ChevronDown, ChevronUp } from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { DataTable } from "@/components/ui/data-table";
import { Panel } from "@/components/ui/panel";
import type { SeriesPoint } from "@/lib/api/generated";
import { formatDateTime } from "@/lib/format/date-time";
import { formatLoss, formatMs } from "@/lib/format/measurements";

/** The numbers behind the charts, newest first, for those who ask for them. */
export function PointTable({ points }: { points: SeriesPoint[] }) {
  const [isOpen, setIsOpen] = useState(false);
  return (
    <Panel
      title="Numbers behind the charts"
      actions={
        <Button
          icon={isOpen ? ChevronUp : ChevronDown}
          aria-expanded={isOpen}
          onClick={() => setIsOpen(!isOpen)}
        >
          {isOpen ? "Hide" : "Show"}
        </Button>
      }
    >
      {isOpen && (
        <div className="max-h-96 overflow-y-auto">
          <DataTable
            caption="Latency, packet loss and jitter over time"
            columns={[
              { header: "From", render: (point) => formatDateTime(point.at) },
              { header: "Latency", render: (point) => formatMs(point.avg_ms) },
              { header: "Fastest", render: (point) => formatMs(point.min_ms) },
              { header: "Slowest", render: (point) => formatMs(point.max_ms) },
              {
                header: "Jitter",
                render: (point) => formatMs(point.jitter_ms),
              },
              {
                header: "Packet loss",
                render: (point) => formatLoss(point.loss_percent),
              },
              { header: "Checks", render: (point) => point.checks },
            ]}
            rows={[...points].reverse()}
            rowKey={(point) => point.at}
            emptyMessage="No checks in this time."
          />
        </div>
      )}
    </Panel>
  );
}
