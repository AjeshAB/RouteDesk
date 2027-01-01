"use client";

import { Select } from "./select";
import type { SelectOption } from "./select-option";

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
  className = "sm:max-w-52",
  ...select
}: FilterSelectProps) {
  return (
    <Select
      aria-label={label}
      emptyLabel={anyLabel}
      className={className}
      {...select}
    />
  );
}
