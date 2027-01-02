"use client";

import { ChartLine } from "lucide-react";

import { Badge } from "@/components/ui/badge";
import { ButtonLink } from "@/components/ui/button";
import { useCan } from "@/features/auth/current-user-provider";
import { ChecksBar } from "@/features/monitoring/checks-bar";
import { PingButton } from "@/features/monitoring/ping-button";
import { STATUSES } from "@/features/monitoring/statuses";
import type { WallLink } from "@/lib/api/generated";
import { formatLoss, formatMs } from "@/lib/format/measurements";

import { problemTime } from "./problem-time";
import { WallMonitorButton } from "./wall-monitor-button";
import { WallTicket } from "./wall-ticket";

const STRIPES = {
  down: "bg-bad-mark",
  weak: "bg-warn-mark",
} as const;

interface WallTileProps {
  entry: WallLink;
  /** The time the board was drawn, so every tile counts from the same moment. */
  now: number;
}

/**
 * One link with a problem: where it is, for how long, its latest checks, its
 * ticket and the same actions as the live view and the link's uptime page.
 *
 * Every tile has the same rows in the same order, and long names are cut to
 * one line, so that tiles side by side line up and end at the same height.
 * The actions sit in a footer at the bottom, small enough to fit on one line.
 */
export function WallTile({ entry, now }: WallTileProps) {
  const { link, location_works, ticket } = entry;
  const canSeeUptime = useCan("monitoring.view");
  const canChange = useCan("monitoring.toggle");
  const canPing = useCan("monitoring.ping");
  const status = STATUSES[link.status];
  const latest = link.recent.at(-1);
  const stripe = link.status === "down" ? STRIPES.down : STRIPES.weak;
  const circuit = [link.isp_name, link.role_name].filter(Boolean).join(", ");
  const address = [link.code, link.address].filter(Boolean).join(", ");
  const hasActions = canSeeUptime || canChange || (canPing && !!link.address);
  return (
    <article
      aria-label={`${link.isp_name} at ${link.location_name}, ${status.label}`}
      className="rounded-panel border-line bg-panel relative flex h-full min-w-0 flex-col overflow-hidden border"
    >
      {/* A straight stripe, cut by the rounded corners. A thick left border
          bends around them instead. */}
      <span
        aria-hidden
        className={`absolute inset-y-0 left-0 w-1.5 ${stripe}`}
      />
      <div className="flex flex-1 flex-col gap-3 p-4 pl-6">
        <header className="min-w-0">
          <h3
            className="truncate text-lg leading-snug font-semibold"
            title={link.location_name}
          >
            {link.location_name}
          </h3>
          <p
            className="text-ink-muted truncate text-sm"
            title={link.project_name}
          >
            {link.project_name}
          </p>
        </header>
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
        <div className="min-w-0">
          <p className="truncate font-medium" title={circuit}>
            {circuit}
          </p>
          <p className="text-ink-muted truncate text-sm" title={address}>
            {address}
          </p>
        </div>
        <div className="flex items-end justify-between gap-3">
          <dl className="flex shrink-0 gap-4 text-sm">
            <div>
              <dt className="text-ink-muted">Latency</dt>
              <dd className="font-medium">{formatMs(latest?.avg_ms)}</dd>
            </div>
            <div>
              <dt className="text-ink-muted">Loss</dt>
              <dd className="font-medium">
                {formatLoss(latest?.loss_percent)}
              </dd>
            </div>
          </dl>
          {/* On a narrow tile the oldest checks are cut off on the left, so
              the newest stay in view. */}
          <div className="flex min-w-0 justify-end overflow-hidden">
            <ChecksBar checks={link.recent} />
          </div>
        </div>
        {/* Pushed to the bottom, so the tickets of tiles side by side line up. */}
        <div className="mt-auto">
          <WallTicket ticket={ticket} linkId={link.link_id} />
        </div>
      </div>
      {hasActions && (
        <footer className="border-line flex flex-wrap gap-1.5 border-t px-3 py-3 pl-6">
          {canSeeUptime && (
            <ButtonLink
              icon={ChartLine}
              size="small"
              href={`/operations/links/${link.link_id}/monitoring`}
            >
              Uptime
            </ButtonLink>
          )}
          <WallMonitorButton linkId={link.link_id} />
          {link.address && (
            <PingButton
              linkId={link.link_id}
              name={link.code}
              isCompact
              size="small"
            />
          )}
        </footer>
      )}
    </article>
  );
}
