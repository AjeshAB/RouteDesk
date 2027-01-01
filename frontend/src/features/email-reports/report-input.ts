import type {
  EmailReportInput,
  ReportKind,
  ScheduledReportResponse,
} from "@/lib/api/generated";

/** A new report, which goes out on working days in the morning. */
export function newReport(kind: ReportKind): EmailReportInput {
  return {
    name: "",
    kind,
    is_on: true,
    team_id: null,
    schedule: {
      frequency: "daily",
      weekdays: [1, 2, 3, 4, 5, 6],
      month_day: 1,
      at: "09:00:00",
    },
    recipients: { role_ids: [], user_ids: [], emails: [] },
    days_ahead: 0,
    skips_empty: true,
  };
}

/** What can be changed about a report, without what only the list shows. */
export function inputOf(report: ScheduledReportResponse): EmailReportInput {
  const {
    name,
    kind,
    is_on,
    team_id,
    schedule,
    recipients,
    days_ahead,
    skips_empty,
  } = report;
  return {
    name,
    kind,
    is_on,
    team_id,
    schedule,
    recipients,
    days_ahead,
    skips_empty,
  };
}
