"use client";

import type { ReactNode } from "react";

interface CheckboxProps {
  label: ReactNode;
  description?: ReactNode;
  isChecked: boolean;
  /** Some, but not all, of what this box stands for is ticked. */
  isPartlyChecked?: boolean;
  isDisabled?: boolean;
  onChange: (isChecked: boolean) => void;
}

/** A tick box with a label and an optional line of explanation. */
export function Checkbox({
  label,
  description,
  isChecked,
  isPartlyChecked = false,
  isDisabled = false,
  onChange,
}: CheckboxProps) {
  return (
    <label
      className={`flex min-h-9 items-start gap-2.5 py-1.5 ${isDisabled ? "text-ink-muted cursor-not-allowed" : "cursor-pointer"}`}
    >
      <input
        type="checkbox"
        checked={isChecked}
        disabled={isDisabled}
        // The browser only offers "partly ticked" as a property, not in HTML.
        ref={(input) => {
          if (input) input.indeterminate = isPartlyChecked && !isChecked;
        }}
        onChange={(event) => onChange(event.target.checked)}
        className="accent-brand mt-0.5 size-4.5 shrink-0"
      />
      <span className="min-w-0">
        {label}
        {description && (
          <span className="text-ink-muted block text-sm">{description}</span>
        )}
      </span>
    </label>
  );
}
