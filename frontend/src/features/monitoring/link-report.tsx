"use client";

import { DataTable } from "@/components/ui/data-table";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Pagination } from "@/components/ui/pagination";
import { TextLink } from "@/components/ui/text-link";
import { usePortalPath } from "@/features/auth/use-portal-path";
import { formatDuration } from "@/lib/format/duration";
import { formatLoss, formatMs, formatUptime } from "@/lib/format/measurements";

import { useUptimeReport, type UptimeReportQuery } from "./use-uptime-report";

/** One page of links with their figures over a time. */
export function LinkReport({
  query,
  onPage,
}: {
  query: UptimeReportQuery;
  onPage: (page: number) => void;
}) {
  const portalPath = usePortalPath();
  const report = useUptimeReport(query);
  return (
    <>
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
            onChange={onPage}
          />
        </div>
      )}
    </>
  );
}
