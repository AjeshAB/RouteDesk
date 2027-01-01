"use client";

import { Badge } from "@/components/ui/badge";
import { ButtonLink } from "@/components/ui/button";
import { TextLink } from "@/components/ui/text-link";
import { useCan } from "@/features/auth/current-user-provider";
import { ChecksBar } from "@/features/monitoring/checks-bar";
import { PingButton } from "@/features/monitoring/ping-button";
import { STATUSES } from "@/features/monitoring/statuses";
import type { WallLink } from "@/lib/api/generated";
import { formatLoss, formatMs } from "@/lib/format/measurements";

import { problemTime } from "./problem-time";
import { WallMonitorButton } from "./wall-monitor-button";

const EDGES = {
  down: "border-l-bad-mark",
  weak: "border-l-warn-mark",
} as const;

interface WallTileProps {
  entry: WallLink;
  /** The time the board was drawn, so every tile counts from the same moment. */
  now: number;
}

/**
 * One link with a problem: where it is, for how long, its latest checks, and
 * the same actions as the live view and the link's uptime page.
 */
export function WallTile({ entry, now }: WallTileProps) {
  const { link, location_works, ticket } = entry;
  const canSeeUptime = useCan("monitoring.view");
  const canRaise = useCan("tickets.create");
  const status = STATUSES[link.status];
  const latest = link.recent.at(-1);
  const edge = link.status === "down" ? EDGES.down : EDGES.weak;
  return (
    <article
      aria-label={`${link.isp_name} at ${link.location_name}, ${status.label}`}
      className={`rounded-panel border-line bg-panel flex min-w-0 flex-col gap-3 border border-l-8 p-4 ${edge}`}
    >
      <header className="flex flex-wrap items-start justify-between gap-2">
        <div className="min-w-0">
          <h3 className="truncate text-lg font-semibold">
            {link.location_name}
          </h3>
          <p className="text-ink-muted truncate text-sm">{link.project_name}</p>
        </div>
        <div className="flex flex-wrap gap-1.5">
          <Badge tone={status.tone}>
            {problemTime(status.label, link.status_since, now)}
          </Badge>
          {link.status === "down" &&
            (location_works ? (
              <Badge tone="warn">On backup</Badge>
            ) : (
              <Badge tone="bad">Site cut off</Badge>
            ))}
        </div>
      </header>
      <p>
        <span className="font-medium">
          {[link.isp_name, link.role_name].filter(Boolean).join(", ")}
        </span>
        <span className="text-ink-muted block text-sm">
          {[link.code, link.address].filter(Boolean).join(", ")}
        </span>
      </p>
      <div className="flex flex-wrap items-end justify-between gap-3">
        <dl className="flex gap-4 text-sm">
          <div>
            <dt className="text-ink-muted">Latency</dt>
            <dd className="font-medium">{formatMs(latest?.avg_ms)}</dd>
          </div>
          <div>
            <dt className="text-ink-muted">Loss</dt>
            <dd className="font-medium">{formatLoss(latest?.loss_percent)}</dd>
          </div>
        </dl>
        <ChecksBar checks={link.recent} />
      </div>
      {ticket && (
        <p className="text-sm">
          <TextLink href={`/operations/tickets/${ticket.id}`}>
            {ticket.code}
          </TextLink>{" "}
          {ticket.subject}
          <span className="text-ink-muted"> ({ticket.status_name})</span>
        </p>
      )}
      <div className="flex flex-wrap gap-2">
        {canSeeUptime && (
          <ButtonLink href={`/operations/links/${link.link_id}/monitoring`}>
            Uptime
          </ButtonLink>
        )}
        <WallMonitorButton linkId={link.link_id} />
        {link.address && (
          <PingButton linkId={link.link_id} name={link.code} isCompact />
        )}
        {ticket ? (
          <ButtonLink href={`/operations/tickets/${ticket.id}`}>
            Open ticket
          </ButtonLink>
        ) : (
          canRaise && (
            <ButtonLink href={`/operations/tickets/new?link=${link.link_id}`}>
              Raise ticket
            </ButtonLink>
          )
        )}
      </div>
    </article>
  );
}
