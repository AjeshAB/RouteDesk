import type { WorkCalendarInput } from "@/lib/api/generated";

import { WEEKDAYS } from "@/lib/format/weekdays";

/** Cuts the seconds off a time such as "09:00:00". */
export function shortTime(time: string): string {
  return time.slice(0, 5);
}

/** Says when work goes on: "Mon to Sat 09:00 to 18:00". */
export function describeHours(
  calendar: Pick<WorkCalendarInput, "is_always" | "hours">,
): string {
  if (calendar.is_always) return "Day and night, every day";
  const days = WEEKDAYS.map(({ weekday, short }) => ({
    short,
    hours: (calendar.hours ?? [])
      .filter((span) => span.weekday === weekday)
      .map((span) => `${shortTime(span.from)} to ${shortTime(span.to)}`)
      .join(" and "),
  }));
  // Days that follow each other with the same hours are told together.
  const groups: { first: string; last: string; hours: string }[] = [];
  let before = "";
  for (const { short, hours } of days) {
    const group = groups.at(-1);
    if (hours && group && hours === before) group.last = short;
    else if (hours) groups.push({ first: short, last: short, hours });
    before = hours;
  }
  return groups
    .map(({ first, last, hours }) =>
      first === last ? `${first} ${hours}` : `${first} to ${last} ${hours}`,
    )
    .join(", ");
}
