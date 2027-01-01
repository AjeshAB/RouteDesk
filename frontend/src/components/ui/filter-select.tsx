"use client";

import { Select } from "./select";
import type { SelectOption } from "./select-field";

interface FilterSelectProps {
  /** Names the filter for screen readers. */
  label: string;
  /** Text of the entry that switches the filter off, such as "Any status". */
  anyLabel: string;
  options: SelectOption[];
  value: string;
  onChange: (value: string) => void;
  className?: string;
}

/** A drop-down list above a table that narrows it down. */
export function FilterSelect({
  label,
  anyLabel,
  options,
  value,
  onChange,
  className = "sm:max-w-52",
}: FilterSelectProps) {
  return (
    <Select
      aria-label={label}
      className={className}
      value={value}
      onChange={(event) => onChange(event.target.value)}
    >
      <option value="">{anyLabel}</option>
      {options.map((option) => (
        <option key={option.value} value={option.value}>
          {option.label}
        </option>
      ))}
    </Select>
  );
}
