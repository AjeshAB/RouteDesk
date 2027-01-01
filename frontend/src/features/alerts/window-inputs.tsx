"use client";

import { Checkbox } from "@/components/ui/checkbox";
import { SelectField } from "@/components/ui/select-field";
import { TextField } from "@/components/ui/text-field";
import type { AlertWindow, OutsideWindow } from "@/lib/api/generated";

/** Office hours, to start from. */
const OFFICE_HOURS: AlertWindow = {
  days: [1, 2, 3, 4, 5, 6],
  from: "09:00:00",
  to: "18:00:00",
  outside: "hold",
};

const DAYS = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

interface WindowInputsProps {
  value: AlertWindow | null;
  errors?: Record<string, string>;
  onChange: (value: AlertWindow | null) => void;
}

/** The days and hours in which people want to be told. */
export function WindowInputs({
  value,
  errors = {},
  onChange,
}: WindowInputsProps) {
  return (
    <>
      <Checkbox
        label="Only on certain days and hours"
        description="In the time zone of the location."
        isChecked={value !== null}
        onChange={(isLimited) => onChange(isLimited ? OFFICE_HOURS : null)}
      />
      {value && (
        <>
          <fieldset>
            <legend className="font-medium">Days</legend>
            <div className="flex flex-wrap gap-x-4">
              {DAYS.map((name, index) => {
                const day = index + 1;
                return (
                  <Checkbox
                    key={name}
                    label={name}
                    isChecked={value.days.includes(day)}
                    onChange={(isChecked) =>
                      onChange({
                        ...value,
                        days: isChecked
                          ? [...value.days, day]
                          : value.days.filter((other) => other !== day),
                      })
                    }
                  />
                );
              })}
            </div>
            {errors.window_days && (
              <p className="text-bad text-sm">{errors.window_days}</p>
            )}
          </fieldset>
          <div className="grid grid-cols-2 gap-4">
            <TextField
              label="From"
              type="time"
              required
              value={value.from.slice(0, 5)}
              onChange={(from) => onChange({ ...value, from: `${from}:00` })}
            />
            <TextField
              label="To"
              type="time"
              required
              error={errors.window_to}
              value={value.to.slice(0, 5)}
              onChange={(to) => onChange({ ...value, to: `${to}:00` })}
            />
          </div>
          <SelectField
            label="At other times"
            options={[
              { value: "hold", label: "Wait until the next of these hours" },
              { value: "drop", label: "Send no email, only list it here" },
            ]}
            value={value.outside}
            onChange={(outside) =>
              onChange({ ...value, outside: outside as OutsideWindow })
            }
          />
        </>
      )}
    </>
  );
}
