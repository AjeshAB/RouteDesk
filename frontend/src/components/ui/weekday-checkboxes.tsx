"use client";

import { WEEKDAYS } from "@/lib/format/weekdays";

import { Checkbox } from "./checkbox";

interface WeekdayCheckboxesProps {
  legend: string;
  error?: string;
  /** The ticked days, from 1 for Monday to 7 for Sunday. */
  value: number[];
  onChange: (days: number[]) => void;
}

/** A tick box for each day of the week. */
export function WeekdayCheckboxes({
  legend,
  error,
  value,
  onChange,
}: WeekdayCheckboxesProps) {
  return (
    <fieldset>
      <legend className="font-medium">{legend}</legend>
      <div className="flex flex-wrap gap-x-4">
        {WEEKDAYS.map(({ weekday, label }) => (
          <Checkbox
            key={weekday}
            label={label.slice(0, 3)}
            isChecked={value.includes(weekday)}
            onChange={(isChecked) =>
              onChange(
                isChecked
                  ? [...value, weekday]
                  : value.filter((day) => day !== weekday),
              )
            }
          />
        ))}
      </div>
      {error && <p className="text-bad text-sm">{error}</p>}
    </fieldset>
  );
}
