import { Pin, PinOff } from "lucide-react";
import Link from "next/link";

import { ChecksBar } from "@/features/monitoring/checks-bar";
import { STATUSES } from "@/features/monitoring/statuses";
import type { MonitoredLink, MonitoringStatus } from "@/lib/api/generated";
import { formatDuration } from "@/lib/format/duration";
import { formatLoss, formatMs } from "@/lib/format/measurements";

import { MiniPingButton, ROW_BUTTON_LOOK } from "./mini-ping-button";
import { problemTime } from "./problem-time";

const DOTS: Record<MonitoringStatus, string> = {
  down: "bg-bad-mark",
  weak: "bg-warn-mark",
  up: "bg-good-mark",
  waiting: "bg-line-strong",
  unmonitored: "bg-line-strong",
};

const TIMES: Record<MonitoringStatus, string> = {
  down: "text-bad",
  weak: "text-warn",
  up: "text-good",
  waiting: "text-ink-muted",
  unmonitored: "text-ink-muted",
};

interface MiniWallRowProps {
  link: MonitoredLink;
  /** Whether another link at the same place works. Unknown for pinned links. */
  locationWorks?: boolean;
  /** The time the list was loaded, so every row counts from the same moment. */
  now: number;
  /** Whether the name leads to the link's uptime page. */
  canOpen: boolean;
  isPinned: boolean;
  /** Left out when no more links can be pinned. */
  onTogglePin?: () => void;
}

/**
 * One link: where, which line, for how long, its latest checks as a small
 * graph, and buttons to pin it and to ping it. A row that is new fades in, so
 * a link that just went down stands out, and the dot of a link that is down
 * sends out rings, like a ping that gets no answer.
 */
export function MiniWallRow({
  link,
  locationWorks,
  now,
  canOpen,
  isPinned,
  onTogglePin,
}: MiniWallRowProps) {
  const status = STATUSES[link.status];
  const isDown = link.status === "down";
  const since = link.status_since
    ? formatDuration(Math.max(0, (now - Date.parse(link.status_since)) / 1000))
    : status.label;
  const where = isDown && locationWorks === false ? "site cut off" : undefined;
  const title = [problemTime(status.label, link.status_since, now), where]
    .filter(Boolean)
    .join(", ");
  const latest = link.recent.at(-1);
  const figures = [
    [link.isp_name, link.code].join(", "),
    latest && formatMs(latest.avg_ms),
    latest && `${formatLoss(latest.loss_percent)} lost`,
  ].filter(Boolean);
  const pinLabel = isPinned ? "Unpin" : "Pin to the top";
  return (
    <li className="fade-in hover:bg-well rounded-xl px-2 py-2 transition-colors duration-150">
      <div className="flex items-start gap-2.5">
        <span aria-hidden className="relative mt-1.5 flex size-2.5 shrink-0">
          {isDown && (
            <span className="bg-bad-mark absolute inline-flex size-full animate-ping rounded-full opacity-60" />
          )}
          <span
            className={`relative inline-flex size-2.5 rounded-full ${DOTS[link.status]}`}
          />
        </span>
        <div className="flex min-w-0 flex-1 flex-col gap-1">
          <div className="flex min-w-0 items-baseline gap-2">
            {canOpen ? (
              <Link
                href={`/operations/links/${link.link_id}/monitoring`}
                className="min-w-0 flex-1 truncate font-medium hover:underline"
                title={link.location_name}
              >
                {link.location_name}
              </Link>
            ) : (
              <span className="min-w-0 flex-1 truncate font-medium">
                {link.location_name}
              </span>
            )}
            <span className="sr-only">{title}</span>
            <span
              aria-hidden
              title={title}
              className={`shrink-0 text-sm font-semibold ${TIMES[link.status]}`}
            >
              {since}
            </span>
          </div>
          <p className="text-ink-muted truncate text-sm">
            {figures.join(" · ")}
          </p>
          <div className="flex items-center justify-between gap-2">
            {/* On a narrow panel the oldest checks are cut off on the left. */}
            <div className="flex min-w-0 justify-end overflow-hidden">
              <ChecksBar checks={link.recent} />
            </div>
            <div className="flex shrink-0 items-center">
              {(onTogglePin || isPinned) && (
                <button
                  type="button"
                  aria-pressed={isPinned}
                  aria-label={`${pinLabel}: ${link.location_name}`}
                  title={pinLabel}
                  onClick={onTogglePin}
                  className={ROW_BUTTON_LOOK}
                >
                  {isPinned ? (
                    <PinOff size={16} aria-hidden />
                  ) : (
                    <Pin size={16} aria-hidden />
                  )}
                </button>
              )}
              {link.address && (
                <MiniPingButton linkId={link.link_id} name={link.code} />
              )}
            </div>
          </div>
        </div>
      </div>
    </li>
  );
}
