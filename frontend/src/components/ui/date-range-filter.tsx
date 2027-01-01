"use client";

import { TextInput } from "./text-input";

interface DateRangeFilterProps {
  /** First and last day, or empty for no limit. */
  from: string;
  to: string;
  onChange: (days: { from?: string; to?: string }) => void;
}

/** Two days above a table that narrow it down. */
export function DateRangeFilter({ from, to, onChange }: DateRangeFilterProps) {
  const days = [
    { name: "from", label: "From", value: from },
    { name: "to", label: "Until", value: to },
  ];
  return (
    <div className="flex flex-wrap gap-3">
      {days.map(({ name, label, value }) => (
        <label key={name} className="flex items-center gap-2">
          <span className="text-ink-muted">{label}</span>
          <TextInput
            type="date"
            className="w-40"
            value={value}
            onChange={(event) => onChange({ [name]: event.target.value })}
          />
        </label>
      ))}
    </div>
  );
}
