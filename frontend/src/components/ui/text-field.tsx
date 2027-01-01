"use client";

import type { ComponentProps } from "react";

import { Field } from "./field";
import { TextInput } from "./text-input";

interface TextFieldProps extends Omit<
  ComponentProps<typeof TextInput>,
  "value" | "onChange"
> {
  label: string;
  hint?: string;
  error?: string;
  value: string | number | null | undefined;
  onChange: (value: string) => void;
}

/** A labelled single-line input. */
export function TextField({
  label,
  hint,
  error,
  value,
  onChange,
  ...rest
}: TextFieldProps) {
  return (
    <Field label={label} hint={hint} error={error}>
      {(control) => (
        <TextInput
          autoComplete="off"
          {...rest}
          {...control}
          value={value ?? ""}
          onChange={(event) => onChange(event.target.value)}
        />
      )}
    </Field>
  );
}
