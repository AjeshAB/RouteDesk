"use client";

import { ChevronDown } from "lucide-react";
import { useRef } from "react";

import { Checkbox } from "./checkbox";
import type { SelectOption } from "./select-field";
import { CONTROL_LOOK } from "./text-input";

interface MultiSelectProps {
  /** Read by screen readers. */
  label: string;
  /** Shown while nothing is ticked. */
  placeholder: string;
  options: SelectOption[];
  value: string[];
  onChange: (value: string[]) => void;
}

/** A drop-down list in which several entries can be ticked. */
export function MultiSelect({
  label,
  placeholder,
  options,
  value,
  onChange,
}: MultiSelectProps) {
  const ref = useRef<HTMLDetailsElement>(null);
  const chosen = value.map(
    (item) => options.find((option) => option.value === item)?.label ?? item,
  );
  const close = () => ref.current?.removeAttribute("open");
  return (
    <details
      ref={ref}
      className="relative w-full min-w-0"
      onBlur={(event) => {
        if (!event.currentTarget.contains(event.relatedTarget)) close();
      }}
      onKeyDown={(event) => {
        if (event.key !== "Escape") return;
        event.preventDefault();
        close();
        ref.current?.querySelector("summary")?.focus();
      }}
    >
      <summary
        aria-label={`${label}: ${chosen.join(", ") || placeholder}`}
        className={`${CONTROL_LOOK} flex list-none items-center justify-between gap-2 [&::-webkit-details-marker]:hidden`}
      >
        <span
          className={chosen.length ? "truncate" : "text-ink-muted truncate"}
        >
          {chosen.join(", ") || placeholder}
        </span>
        <ChevronDown size={16} aria-hidden className="shrink-0" />
      </summary>
      {/* Takes focus, so that a click between two entries does not close it. */}
      <div
        tabIndex={-1}
        className="rounded-control border-line bg-panel absolute z-20 mt-1 max-h-64 w-full min-w-56 overflow-y-auto border px-3 py-1 shadow-lg"
      >
        {options.length === 0 && (
          <p className="text-ink-muted py-2">There is nothing to choose yet.</p>
        )}
        {options.map((option) => (
          <Checkbox
            key={option.value}
            label={option.label}
            isChecked={value.includes(option.value)}
            onChange={(isChecked) =>
              onChange(
                isChecked
                  ? [...value, option.value]
                  : value.filter((item) => item !== option.value),
              )
            }
          />
        ))}
      </div>
    </details>
  );
}
