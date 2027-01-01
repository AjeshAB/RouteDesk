import type { ReportSchedule } from "@/lib/api/generated";
import { WEEKDAYS } from "@/lib/format/weekdays";

/** Says when a report goes out, such as "Every Monday at 09:00". */
export function describeSchedule(schedule: ReportSchedule): string {
  const time = schedule.at.slice(0, 5);
  return `${describeDays(schedule)} at ${time}`;
}

function describeDays({
  frequency,
  weekdays,
  month_day,
}: ReportSchedule): string {
  if (frequency === "monthly") return `On day ${month_day} of every month`;
  const names = WEEKDAYS.filter(({ weekday }) =>
    weekdays.includes(weekday),
  ).map(({ label }) => label);
  if (names.length === 7) return "Every day";
  // From three days in a row on, a span is easier to read than a list.
  const isInARow = weekdays.length === weekdays.at(-1)! - weekdays[0]! + 1;
  if (names.length > 2 && isInARow) return `${names[0]} to ${names.at(-1)}`;
  return `Every ${names.join(", ")}`;
}
