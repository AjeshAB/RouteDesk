"use client";

import { Field } from "./field";
import { Select } from "./select";

/** One entry of a drop-down list. */
export interface SelectOption {
  value: string;
  label: string;
}

interface SelectFieldProps {
  label: string;
  hint?: string;
  error?: string;
  options: SelectOption[];
  /** Text of an empty first entry. Leave out if a choice is always made. */
  emptyLabel?: string;
  required?: boolean;
  value: string | null | undefined;
  onChange: (value: string) => void;
}

/** A labelled drop-down list. */
export function SelectField({
  label,
  hint,
  error,
  options,
  emptyLabel,
  required,
  value,
  onChange,
}: SelectFieldProps) {
  return (
    <Field label={label} hint={hint} error={error}>
      {(control) => (
        <Select
          {...control}
          required={required}
          value={value ?? ""}
          onChange={(event) => onChange(event.target.value)}
        >
          {emptyLabel !== undefined && <option value="">{emptyLabel}</option>}
          {options.map((option) => (
            <option key={option.value} value={option.value}>
              {option.label}
            </option>
          ))}
        </Select>
      )}
    </Field>
  );
}
