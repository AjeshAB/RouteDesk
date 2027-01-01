import { Alert } from "@/components/ui/alert";
import { useCurrentUser } from "@/features/auth/current-user-provider";
import type { MonitorSummary } from "@/lib/api/generated";
import { formatDateTime } from "@/lib/format/date-time";

/** Warns when links are not being checked, so that nobody trusts old figures. */
export function StoppedNotice({
  summary,
}: {
  summary: Pick<MonitorSummary, "is_stopped" | "last_checked_at"> | undefined;
}) {
  const isStaff = useCurrentUser().portal === "operations";
  if (!summary?.is_stopped) return null;
  return (
    <Alert tone="warn">
      {summary.last_checked_at
        ? `No link was checked since ${formatDateTime(summary.last_checked_at)}, so what you see here may be out of date.`
        : "No link was checked yet."}
      {isStaff &&
        " Ask whoever runs the server whether the monitoring program is running and online."}
    </Alert>
  );
}
