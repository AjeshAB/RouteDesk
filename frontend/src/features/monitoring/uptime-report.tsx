"use client";

import { useState } from "react";

import { DataTable } from "@/components/ui/data-table";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Pagination } from "@/components/ui/pagination";
import { Panel } from "@/components/ui/panel";
import { SelectField } from "@/components/ui/select-field";
import { TextLink } from "@/components/ui/text-link";
import { usePortalPath } from "@/features/auth/use-portal-path";
import type { AnalyticsRange, ReportSort } from "@/lib/api/generated";
import { formatDuration } from "@/lib/format/duration";
import { formatLoss, formatMs, formatUptime } from "@/lib/format/measurements";

import { RangeTabs } from "./range-tabs";
import { RANGES } from "./ranges";
import { useUptimeReport } from "./use-uptime-report";

const SORTS: { value: ReportSort; label: string }[] = [
  { value: "uptime", label: "Lowest uptime first" },
  { value: "outages", label: "Most outages first" },
  { value: "latency", label: "Highest latency first" },
  { value: "loss", label: "Highest packet loss first" },
];

/** A year of every link at once would take too long to add up. */
const REPORT_RANGES = RANGES.filter(({ value }) => value !== "year");

/** Compares all links over a time, the worst first. */
export function UptimeReport() {
  const portalPath = usePortalPath();
  const [range, setRange] = useState<AnalyticsRange>("month");
  const [sort, setSort] = useState<ReportSort>("uptime");
  const [page, setPage] = useState(1);
  const report = useUptimeReport({ range, sort, page });
  return (
    <>
      <RangeTabs
        ranges={REPORT_RANGES}
        value={range}
        onChange={(next) => {
          setRange(next);
          setPage(1);
        }}
      />
      <Panel>
        <div className="max-w-72">
          <SelectField
            label="Order"
            options={SORTS}
            value={sort}
            onChange={(next) => {
              setSort(next as ReportSort);
              setPage(1);
            }}
          />
        </div>
        <ErrorAlert error={report.error} />
        {report.isPending && <Loading />}
        {report.data && (
          <div className={report.isPlaceholderData ? "opacity-60" : undefined}>
            <DataTable
              caption="Uptime of all links"
              columns={[
                {
                  header: "Link",
                  render: (link) => (
                    <>
                      <TextLink
                        href={portalPath(`/links/${link.link_id}/monitoring`)}
                      >
                        {[link.isp_name, link.role_name]
                          .filter(Boolean)
                          .join(", ")}
                      </TextLink>
                      <span className="text-ink-muted block text-sm">
                        {link.code}
                      </span>
                    </>
                  ),
                },
                {
                  header: "Location",
                  render: (link) => (
                    <>
                      {link.location_name}
                      <span className="text-ink-muted block text-sm">
                        {link.project_name}
                      </span>
                    </>
                  ),
                },
                {
                  header: "Uptime",
                  render: (link) => (
                    <strong>{formatUptime(link.uptime_percent)}</strong>
                  ),
                },
                { header: "Outages", render: (link) => link.outages },
                {
                  header: "Time down",
                  render: (link) =>
                    link.down_seconds > 0
                      ? formatDuration(link.down_seconds)
                      : "–",
                },
                {
                  header: "Longest",
                  render: (link) =>
                    link.longest_outage_seconds > 0
                      ? formatDuration(link.longest_outage_seconds)
                      : "–",
                },
                { header: "Latency", render: (link) => formatMs(link.avg_ms) },
                {
                  header: "Jitter",
                  render: (link) => formatMs(link.jitter_ms),
                },
                {
                  header: "Packet loss",
                  render: (link) => formatLoss(link.loss_percent),
                },
              ]}
              rows={report.data.items}
              rowKey={(link) => link.link_id}
              emptyMessage="No link was checked in this time."
            />
            <Pagination
              page={report.data.page}
              pageSize={report.data.page_size}
              total={report.data.total}
              onChange={setPage}
            />
          </div>
        )}
      </Panel>
    </>
  );
}
