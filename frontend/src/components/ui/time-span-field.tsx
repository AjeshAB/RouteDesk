"use client";

import { useState } from "react";

import { toNumber } from "@/lib/format/to-number";

import { Field } from "./field";
import { Select } from "./select";
import { TextInput } from "./text-input";

/** What the number counts, by how many minutes it stands for. */
const UNITS = [
  { value: "1", label: "minutes" },
  { value: "60", label: "hours" },
];

interface TimeSpanFieldProps {
  label: string;
  hint?: string;
  error?: string;
  /** Whole minutes. */
  value: number | null | undefined;
  onChange: (minutes: number | null) => void;
}

/** A labelled length of time, in minutes or hours. */
export function TimeSpanField({
  label,
  hint,
  error,
  value,
  onChange,
}: TimeSpanFieldProps) {
  const [size, setSize] = useState(value && value % 60 !== 0 ? 1 : 60);
  return (
    <Field label={label} hint={hint} error={error}>
      {(control) => (
        <div className="grid grid-cols-2 gap-2">
          <TextInput
            {...control}
            type="number"
            min={0}
            step={size === 1 ? 1 : 0.25}
            value={value ? value / size : ""}
            onChange={(event) => {
              const count = toNumber(event.target.value);
              onChange(count ? Math.round(count * size) : null);
            }}
          />
          <Select
            aria-label={`Unit of ${label}`}
            options={UNITS}
            value={String(size)}
            onChange={(unit) => {
              const next = Number(unit);
              setSize(next);
              // The number stays and means something else, as people expect.
              if (value) onChange(Math.round((value / size) * next));
            }}
          />
        </div>
      )}
    </Field>
  );
}
