"use client";

import { DataTable, type Column } from "@/components/ui/data-table";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Pagination } from "@/components/ui/pagination";
import { TextLink } from "@/components/ui/text-link";
import type { LinkGroup } from "@/lib/api/generated";
import { formatDuration } from "@/lib/format/duration";
import { formatLoss, formatMs, formatUptime } from "@/lib/format/measurements";

import { RANGES } from "./ranges";
import { StatusCounts } from "./status-counts";
import { useLinkGroups, type LinkGroupQuery } from "./use-link-groups";

const NAMES = { project: "Project", location: "Location", isp: "ISP" };

interface GroupListProps {
  query: LinkGroupQuery;
  /** The address that shows the links of a group. */
  hrefOf: (group: LinkGroup) => string;
  onPage: (page: number) => void;
}

/**
 * Projects, locations or ISPs with how many of their links work now, and how
 * well they did. Refreshes by itself.
 */
export function GroupList({ query, hrefOf, onPage }: GroupListProps) {
  const groups = useLinkGroups(query);
  const time = RANGES.find(({ value }) => value === query.range)?.label;
  const columns: Column<LinkGroup>[] = [
    {
      header: NAMES[query.by],
      render: (group) => (
        <>
          <TextLink href={hrefOf(group)}>{group.name}</TextLink>
          {group.project_name && (
            <span className="text-ink-muted block text-sm">
              {group.project_name}
            </span>
          )}
        </>
      ),
    },
    ...(query.by === "location"
      ? []
      : [
          {
            header: "Locations",
            render: (group: LinkGroup) => group.locations,
          },
        ]),
    {
      header: "Links now",
      render: (group) => <StatusCounts group={group} />,
    },
    {
      header: `Uptime, ${time}`,
      render: (group) => <strong>{formatUptime(group.uptime_percent)}</strong>,
    },
    { header: "Outages", render: (group) => group.outages },
    {
      header: "Time down",
      render: (group) =>
        group.down_seconds > 0 ? formatDuration(group.down_seconds) : "–",
    },
    { header: "Latency", render: (group) => formatMs(group.avg_ms) },
    {
      header: "Packet loss",
      render: (group) => formatLoss(group.loss_percent),
    },
  ];
  return (
    <>
      <ErrorAlert error={groups.error} />
      {groups.isPending && <Loading />}
      {groups.data && (
        <div className={groups.isPlaceholderData ? "opacity-60" : undefined}>
          <DataTable
            caption="Live status and uptime"
            columns={columns}
            rows={groups.data.items}
            rowKey={(group) => group.id}
            emptyMessage="No links match."
          />
          <Pagination
            page={groups.data.page}
            pageSize={groups.data.page_size}
            total={groups.data.total}
            onChange={onPage}
          />
        </div>
      )}
    </>
  );
}
