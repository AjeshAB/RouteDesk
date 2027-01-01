"use client";

import { useState } from "react";

import { TextField } from "./text-field";

interface ListFieldProps {
  label: string;
  hint?: string;
  error?: string;
  placeholder?: string;
  value: string[];
  onChange: (list: string[]) => void;
}

/** An input for several short values with a comma between them. */
export function ListField({ value, onChange, ...rest }: ListFieldProps) {
  // What is typed is kept as it is, or a comma would vanish while typing.
  const [text, setText] = useState(value.join(", "));
  return (
    <TextField
      {...rest}
      value={text}
      onChange={(next) => {
        setText(next);
        onChange(
          next
            .split(",")
            .map((entry) => entry.trim())
            .filter(Boolean),
        );
      }}
    />
  );
}
