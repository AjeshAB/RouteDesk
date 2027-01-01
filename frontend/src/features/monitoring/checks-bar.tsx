import type { RecentCheck } from "@/lib/api/generated";
import { formatDateTime } from "@/lib/format/date-time";
import { formatLoss, formatMs } from "@/lib/format/measurements";

/** Checks that fit into the bar. */
const PLACES = 30;

/** Height and colour of a check, so that it does not depend on colour alone. */
function look(check: RecentCheck): string {
  if (check.loss_percent >= 100) return "h-6 bg-bad-mark";
  if (check.loss_percent > 0) return "h-4 bg-warn-mark";
  return "h-2.5 bg-good-mark";
}

/**
 * The latest checks of a link as small bars, newest on the right: low and green
 * for answered, higher where pings were lost, full where nothing came back.
 */
export function ChecksBar({ checks }: { checks: RecentCheck[] }) {
  if (checks.length === 0) return <span className="text-ink-muted">–</span>;
  const failed = checks.filter((check) => check.loss_percent >= 100).length;
  return (
    <span
      role="img"
      aria-label={`${failed} of the latest ${checks.length} checks got no answer`}
      className="flex h-6 items-end justify-end gap-0.5"
      style={{ width: PLACES * 5 }}
    >
      {checks.map((check) => (
        <span
          key={check.checked_at}
          title={`${formatDateTime(check.checked_at)}: ${
            check.avg_ms === null || check.avg_ms === undefined
              ? "no answer"
              : `${formatMs(check.avg_ms)}, ${formatLoss(check.loss_percent)} lost`
          }`}
          className={`w-[3px] rounded-sm ${look(check)}`}
        />
      ))}
    </span>
  );
}
