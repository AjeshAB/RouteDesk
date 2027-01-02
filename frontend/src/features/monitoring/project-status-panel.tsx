"use client";

import { Activity, ChartLine } from "lucide-react";

import { ButtonLink } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import { StatTile } from "@/components/ui/stat-tile";
import { useCan } from "@/features/auth/current-user-provider";
import { formatDuration } from "@/lib/format/duration";
import { formatLoss, formatMs, formatUptime } from "@/lib/format/measurements";

import { StatusCounts } from "./status-counts";
import { useLinkGroups } from "./use-link-groups";

/** How the links of a project work now and did in the last 30 days. */
export function ProjectStatusPanel({ projectId }: { projectId: string }) {
  return useCan("monitoring.view") ? <Status projectId={projectId} /> : null;
}

function Status({ projectId }: { projectId: string }) {
  const groups = useLinkGroups({
    by: "project",
    range: "month",
    sort: "name",
    project_id: projectId,
  });
  const group = groups.data?.items[0];
  const query = `project=${projectId}`;
  return (
    <Panel
      title="Live status"
      actions={
        group && (
          <>
            <ButtonLink
              icon={Activity}
              href={`/operations/monitoring?${query}`}
            >
              Live view
            </ButtonLink>
            <ButtonLink icon={ChartLine} href={`/operations/uptime?${query}`}>
              Uptime report
            </ButtonLink>
          </>
        )
      }
    >
      <ErrorAlert error={groups.error} />
      {groups.isPending && <Loading />}
      {groups.data && !group && (
        <p className="text-ink-muted">This project has no links yet.</p>
      )}
      {group && (
        <>
          <StatusCounts group={group} />
          <dl className="grid grid-cols-2 gap-3 xl:grid-cols-4">
            <StatTile
              label="Uptime, 30 days"
              value={formatUptime(group.uptime_percent)}
              note="Average of its links"
            />
            <StatTile
              label="Outages"
              value={group.outages}
              note={
                group.down_seconds > 0
                  ? `${formatDuration(group.down_seconds)} down in total`
                  : "Never down"
              }
            />
            <StatTile label="Average latency" value={formatMs(group.avg_ms)} />
            <StatTile
              label="Packet loss"
              value={formatLoss(group.loss_percent)}
            />
          </dl>
        </>
      )}
    </Panel>
  );
}
