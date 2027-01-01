"use client";

import { Field } from "./field";
import { TextArea } from "./text-area";

interface TextAreaFieldProps {
  label: string;
  hint?: string;
  error?: string;
  required?: boolean;
  /** Lines that fit without scrolling. */
  rows?: number;
  value: string | null | undefined;
  onChange: (value: string) => void;
}

/** A labelled input for several lines of text. */
export function TextAreaField({
  label,
  hint,
  error,
  required,
  rows,
  value,
  onChange,
}: TextAreaFieldProps) {
  return (
    <Field label={label} hint={hint} error={error}>
      {(control) => (
        <TextArea
          {...control}
          required={required}
          rows={rows}
          value={value ?? ""}
          onChange={(event) => onChange(event.target.value)}
        />
      )}
    </Field>
  );
}
