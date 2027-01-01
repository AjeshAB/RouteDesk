"use client";

import { Field } from "./field";
import { Select } from "./select";
import type { SelectOption } from "./select-option";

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
  value,
  ...select
}: SelectFieldProps) {
  return (
    <Field label={label} hint={hint} error={error}>
      {(control) => <Select {...control} {...select} value={value ?? ""} />}
    </Field>
  );
}
