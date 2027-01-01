"use client";

import { SelectField } from "@/components/ui/select-field";
import { TextField } from "@/components/ui/text-field";
import { WeekdayCheckboxes } from "@/components/ui/weekday-checkboxes";
import type { ReportFrequency, ReportSchedule } from "@/lib/api/generated";
import { toNumber } from "@/lib/format/to-number";
import { WEEKDAYS } from "@/lib/format/weekdays";

const FREQUENCIES: { value: ReportFrequency; label: string }[] = [
  { value: "daily", label: "Every day, or on some days" },
  { value: "weekly", label: "Once a week" },
  { value: "monthly", label: "Once a month" },
];

interface ScheduleInputsProps {
  value: ReportSchedule;
  /** Whose clock counts. */
  timeZone: string;
  errors?: Record<string, string>;
  onChange: (value: ReportSchedule) => void;
}

/** The days and the time at which a report goes out. */
export function ScheduleInputs({
  value,
  timeZone,
  errors = {},
  onChange,
}: ScheduleInputsProps) {
  const { frequency, weekdays } = value;
  return (
    <>
      <div className="grid gap-4 sm:grid-cols-2">
        <SelectField
          label="How often"
          options={FREQUENCIES}
          value={frequency}
          onChange={(next) =>
            onChange({
              ...value,
              frequency: next as ReportFrequency,
              // A weekly report has one day.
              weekdays: next === "weekly" ? [weekdays[0] ?? 1] : weekdays,
            })
          }
        />
        <TextField
          label="Time"
          hint={`In the time zone of your company, ${timeZone}.`}
          type="time"
          required
          value={value.at.slice(0, 5)}
          onChange={(at) => onChange({ ...value, at: `${at}:00` })}
        />
      </div>
      {frequency === "daily" && (
        <WeekdayCheckboxes
          legend="Days"
          error={errors.weekdays}
          value={weekdays}
          onChange={(days) => onChange({ ...value, weekdays: days })}
        />
      )}
      {frequency === "weekly" && (
        <SelectField
          label="Day"
          error={errors.weekdays}
          options={WEEKDAYS.map(({ weekday, label }) => ({
            value: String(weekday),
            label,
          }))}
          value={String(weekdays[0] ?? 1)}
          onChange={(day) => onChange({ ...value, weekdays: [Number(day)] })}
        />
      )}
      {frequency === "monthly" && (
        <TextField
          label="Day of the month"
          type="number"
          min={1}
          max={28}
          required
          error={errors.month_day}
          value={value.month_day}
          onChange={(text) =>
            onChange({ ...value, month_day: toNumber(text) ?? 1 })
          }
        />
      )}
    </>
  );
}
