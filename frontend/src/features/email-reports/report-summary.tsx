import { Badge } from "@/components/ui/badge";
import type { ScheduledReportResponse } from "@/lib/api/generated";
import { formatDateTime } from "@/lib/format/date-time";
import { plural } from "@/lib/format/plural";

import { describeSchedule } from "./describe-schedule";

/** When a report goes out, and what became of the last one. */
export function ReportSummary({ report }: { report: ScheduledReportResponse }) {
  const { last_run: last } = report;
  return (
    <>
      <span className="flex flex-wrap items-center gap-2 font-medium">
        {report.name}
        <Badge tone={report.is_on ? "good" : "neutral"}>
          {report.is_on ? "On" : "Off"}
        </Badge>
      </span>
      <span className="text-ink-muted block text-sm">
        {describeSchedule(report.schedule)}.
        {/* Has no time zone, so it reads as the clock of the company. */}
        {report.next_at && ` Next on ${formatDateTime(report.next_at)}.`}
        {last &&
          ` Last written on ${formatDateTime(last.at)}, sent to ${plural(last.sent, "recipient")}.`}
      </span>
      {last && last.waiting + last.failed > 0 && (
        <span className="text-bad block text-sm">
          {last.waiting > 0 && `${last.waiting} not sent yet. `}
          {last.failed > 0 && `${last.failed} given up. `}
          {last.problem && `The mail server said: ${last.problem}`}
        </span>
      )}
    </>
  );
}
