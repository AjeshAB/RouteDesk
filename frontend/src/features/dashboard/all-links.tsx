"use client";

import { ChoiceTabs } from "@/components/ui/choice-tabs";
import { DataTable } from "@/components/ui/data-table";
import { Pagination } from "@/components/ui/pagination";
import { Panel } from "@/components/ui/panel";
import { StatusBadge } from "@/features/monitoring/status-badge";
import { STATUS_ORDER } from "@/features/monitoring/statuses";
import type {
  CustomerPerformance,
  DashboardSite,
  MonitoringStatus,
} from "@/lib/api/generated";
import { formatLoss, formatMs, formatUptime } from "@/lib/format/measurements";
import { useListFilters } from "@/lib/use-list-filters";

import { formatSpeed } from "./format-speed";
import { linkName } from "./link-name";
import { RecordLink } from "./record-link";

const TABS: { value: MonitoringStatus | ""; label: string }[] = [
  { value: "", label: "All" },
  { value: "up", label: "Up" },
  { value: "weak", label: "Weak" },
  { value: "down", label: "Down" },
];
const PAGE_SIZE = 10;

interface AllLinksProps {
  sites: DashboardSite[];
  /** Missing while it loads. */
  performance: CustomerPerformance | undefined;
}

/** Every link with its latest check and its month, problems first. */
export function AllLinks({ sites, performance }: AllLinksProps) {
  const { filters, setFilter, page, setPage } = useListFilters({ status: "" });
  const figures = new Map(
    performance?.links.map((link) => [link.link_id, link]),
  );
  const rows = sites
    .flatMap((site) => site.links.map((link) => ({ site, link })))
    .filter(({ link }) => !filters.status || link.status === filters.status)
    .sort(
      (a, b) =>
        STATUS_ORDER.indexOf(a.link.status) -
        STATUS_ORDER.indexOf(b.link.status),
    );
  // Links can recover while someone is on the last page.
  const shownPage = Math.min(
    page,
    Math.max(1, Math.ceil(rows.length / PAGE_SIZE)),
  );
  return (
    <Panel
      title="All links"
      description="Latency is from the latest check. Quality and uptime are from the last 30 days."
    >
      <ChoiceTabs
        label="Status"
        options={TABS}
        value={filters.status as MonitoringStatus | ""}
        onChange={(status) => setFilter("status", status)}
      />
      <DataTable
        caption="All links"
        rows={rows.slice((shownPage - 1) * PAGE_SIZE, shownPage * PAGE_SIZE)}
        rowKey={({ link }) => link.id}
        emptyMessage={filters.status ? "No links match." : "No links yet."}
        columns={[
          {
            header: "Link",
            render: ({ link }) => (
              <>
                <RecordLink path={`/links/${link.id}/monitoring`}>
                  {linkName(link)}
                </RecordLink>
                <span className="text-ink-muted block text-sm">
                  {link.code}
                </span>
              </>
            ),
          },
          {
            header: "Location",
            render: ({ site }) => (
              <>
                {site.name}
                <span className="text-ink-muted block text-sm">
                  {site.city ?? site.project_name}
                </span>
              </>
            ),
          },
          {
            header: "Status",
            render: ({ link }) => <StatusBadge status={link.status} />,
          },
          { header: "Latency", render: ({ link }) => formatMs(link.avg_ms) },
          {
            header: "Packet loss",
            render: ({ link }) => formatLoss(link.loss_percent),
          },
          {
            header: "Quality",
            render: ({ link }) =>
              formatUptime(figures.get(link.id)?.quality_percent),
          },
          {
            header: "Uptime",
            render: ({ link }) =>
              formatUptime(figures.get(link.id)?.uptime_percent),
          },
          { header: "Bandwidth", render: ({ link }) => formatSpeed(link) },
        ]}
      />
      <Pagination
        page={shownPage}
        pageSize={PAGE_SIZE}
        total={rows.length}
        onChange={setPage}
      />
    </Panel>
  );
}
