import Link from "next/link";

import { STATUSES } from "@/features/monitoring/statuses";
import type { WallLink } from "@/lib/api/generated";
import { formatDuration } from "@/lib/format/duration";

import { problemTime } from "./problem-time";

interface MiniWallRowProps {
  entry: WallLink;
  /** The time the list was loaded, so every row counts from the same moment. */
  now: number;
  /** Whether the row leads to the link's uptime page. */
  canOpen: boolean;
}

/**
 * One link with a problem, in a single line: where, which line, and for how
 * long. A row that is new fades in, so a link that just went down stands out.
 */
export function MiniWallRow({ entry, now, canOpen }: MiniWallRowProps) {
  const { link, location_works } = entry;
  const isDown = link.status === "down";
  const status = STATUSES[link.status];
  const since = link.status_since
    ? formatDuration(Math.max(0, (now - Date.parse(link.status_since)) / 1000))
    : status.label;
  const where = isDown && !location_works ? "site cut off" : undefined;
  const title = [problemTime(status.label, link.status_since, now), where]
    .filter(Boolean)
    .join(", ");
  const body = (
    <>
      <span
        aria-hidden
        className={`mt-1.5 size-2.5 shrink-0 rounded-full ${isDown ? "bg-bad-mark" : "bg-warn-mark"}`}
      />
      <span className="min-w-0 flex-1">
        <span className="block truncate font-medium">{link.location_name}</span>
        <span className="text-ink-muted block truncate text-sm">
          {[link.isp_name, link.code].join(", ")}
        </span>
      </span>
      <span className="sr-only">{title}</span>
      <span
        aria-hidden
        className={`shrink-0 pt-0.5 text-sm font-semibold ${isDown ? "text-bad" : "text-warn"}`}
      >
        {since}
      </span>
    </>
  );
  const look = "flex items-start gap-2.5 rounded-xl px-2 py-2";
  return (
    <li className="fade-in" title={title}>
      {canOpen ? (
        <Link
          href={`/operations/links/${link.link_id}/monitoring`}
          className={`${look} hover:bg-well transition-colors duration-150`}
        >
          {body}
        </Link>
      ) : (
        <div className={look}>{body}</div>
      )}
    </li>
  );
}
