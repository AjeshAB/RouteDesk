"use client";

import { Coffee, X } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { TextInput } from "@/components/ui/text-input";
import type { WorkHours } from "@/lib/api/generated";

import { shortTime } from "./describe-hours";
import { WEEKDAYS } from "@/lib/format/weekdays";

interface HoursFieldProps {
  value: WorkHours[];
  error?: string;
  onChange: (hours: WorkHours[]) => void;
}

/** When work goes on, on each day of the week. A day can have a break. */
export function HoursField({ value, error, onChange }: HoursFieldProps) {
  const change = (span: WorkHours, part: Partial<WorkHours>) =>
    onChange(
      value.map((item) => (item === span ? { ...span, ...part } : item)),
    );
  const time = (span: WorkHours, side: "from" | "to", label: string) => (
    <TextInput
      type="time"
      required
      aria-label={`${label}: work ${side === "from" ? "starts" : "ends"}`}
      className="max-w-38"
      value={shortTime(span[side])}
      onChange={(event) => change(span, { [side]: event.target.value })}
    />
  );
  return (
    <fieldset>
      <legend className="font-medium">Working hours</legend>
      <ul>
        {WEEKDAYS.map(({ weekday, label }) => {
          const spans = value.filter((span) => span.weekday === weekday);
          // A new day starts like the one before it, which is mostly right.
          const usual = value.at(-1) ?? { from: "09:00", to: "18:00" };
          return (
            <li
              key={weekday}
              className="border-line grid items-start gap-x-3 border-t py-1.5 sm:grid-cols-[8rem_1fr]"
            >
              <Checkbox
                label={label}
                isChecked={spans.length > 0}
                onChange={(works) =>
                  onChange(
                    works
                      ? [...value, { ...usual, weekday }]
                      : value.filter((span) => span.weekday !== weekday),
                  )
                }
              />
              <div className="flex flex-col gap-1.5">
                {spans.map((span, index) => (
                  <div
                    key={index}
                    className="flex flex-wrap items-center gap-2"
                  >
                    {time(span, "from", label)}
                    <span className="text-ink-muted">to</span>
                    {time(span, "to", label)}
                    {index > 0 && (
                      <Button
                        look="quiet"
                        className="px-3"
                        aria-label={`Remove the later hours of ${label}`}
                        onClick={() =>
                          onChange(value.filter((item) => item !== span))
                        }
                      >
                        <X size={18} aria-hidden />
                      </Button>
                    )}
                    {spans.length === 1 && (
                      <Button
                        icon={Coffee}
                        look="quiet"
                        className="px-3"
                        aria-label={`Add hours after a break on ${label}`}
                        onClick={() =>
                          onChange([...value, { weekday, from: "", to: "" }])
                        }
                      >
                        Break
                      </Button>
                    )}
                  </div>
                ))}
              </div>
            </li>
          );
        })}
      </ul>
      {error && <p className="text-bad text-sm">{error}</p>}
    </fieldset>
  );
}
