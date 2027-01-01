"use client";

import { DataTable, type Column } from "@/components/ui/data-table";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Pagination } from "@/components/ui/pagination";
import { TextLink } from "@/components/ui/text-link";
import { useCan } from "@/features/auth/current-user-provider";
import { usePortalPath } from "@/features/auth/use-portal-path";
import type { MonitoredLink } from "@/lib/api/generated";
import { formatDateTime } from "@/lib/format/date-time";
import { formatLoss, formatMs } from "@/lib/format/measurements";

import { ChecksBar } from "./checks-bar";
import { PingButton } from "./ping-button";
import { StatusBadge } from "./status-badge";
import {
  useMonitoredLinks,
  type MonitoredLinkQuery,
} from "./use-monitored-links";

interface LiveLinksProps {
  query: MonitoredLinkQuery;
  /** Leave out where there is only one page. */
  onPage?: (page: number) => void;
  /** Leaves out the location, where the page is about one. */
  isOneLocation?: boolean;
}

/** Links with their live status and latest checks. Refreshes by itself. */
export function LiveLinks({ query, onPage, isOneLocation }: LiveLinksProps) {
  const portalPath = usePortalPath();
  const canPing = useCan("monitoring.ping");
  const links = useMonitoredLinks(query);
  const columns: Column<MonitoredLink>[] = [
    {
      header: "Link",
      render: (link) => (
        <>
          <TextLink href={portalPath(`/links/${link.link_id}/monitoring`)}>
            {[link.isp_name, link.role_name].filter(Boolean).join(", ")}
          </TextLink>
          <span className="text-ink-muted block text-sm">
            {[link.code, link.address].filter(Boolean).join(", ")}
          </span>
        </>
      ),
    },
    ...(isOneLocation
      ? []
      : [
          {
            header: "Location",
            render: (link: MonitoredLink) => (
              <>
                {link.location_name}
                <span className="text-ink-muted block text-sm">
                  {link.project_name}
                </span>
              </>
            ),
          },
        ]),
    {
      header: "Status",
      render: (link) => (
        <>
          <StatusBadge status={link.status} />
          {link.status_since && link.status !== "unmonitored" && (
            <span className="text-ink-muted mt-0.5 block text-sm whitespace-nowrap">
              since {formatDateTime(link.status_since)}
            </span>
          )}
        </>
      ),
    },
    {
      header: "Latency",
      render: (link) => formatMs(link.recent.at(-1)?.avg_ms),
    },
    {
      header: "Loss",
      render: (link) => formatLoss(link.recent.at(-1)?.loss_percent),
    },
    {
      header: "Latest checks",
      render: (link) => <ChecksBar checks={link.recent} />,
    },
    {
      header: "Last answer",
      render: (link) =>
        link.status === "unmonitored" && !link.last_replied_at
          ? "–"
          : formatDateTime(link.last_replied_at),
    },
    ...(canPing
      ? [
          {
            header: "Ping",
            render: (link: MonitoredLink) =>
              link.address && (
                <PingButton linkId={link.link_id} name={link.code} isCompact />
              ),
          },
        ]
      : []),
  ];
  return (
    <>
      <ErrorAlert error={links.error} />
      {links.isPending && <Loading />}
      {links.data && (
        <>
          <DataTable
            caption="Links with their live status"
            columns={columns}
            rows={links.data.items}
            rowKey={(link) => link.link_id}
            emptyMessage={
              query.status || query.search ? "No links match." : "No links yet."
            }
          />
          {onPage && (
            <Pagination
              page={links.data.page}
              pageSize={links.data.page_size}
              total={links.data.total}
              onChange={onPage}
            />
          )}
        </>
      )}
    </>
  );
}
