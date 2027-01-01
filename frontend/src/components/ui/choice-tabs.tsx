"use client";

import type { SelectOption } from "./select-option";

interface ChoiceTabsProps<Value extends string> {
  /** Says what is chosen, for screen readers. */
  label: string;
  options: readonly (SelectOption & { value: Value })[];
  value: Value;
  onChange: (value: Value) => void;
}

/** A few choices side by side, for what the whole page shows. */
export function ChoiceTabs<Value extends string>({
  label,
  options,
  value,
  onChange,
}: ChoiceTabsProps<Value>) {
  return (
    <div
      role="group"
      aria-label={label}
      className="border-line bg-panel rounded-control flex w-fit flex-wrap gap-1 border p-1"
    >
      {options.map((option) => (
        <button
          key={option.value}
          type="button"
          aria-pressed={option.value === value}
          onClick={() => onChange(option.value)}
          className="text-ink-soft hover:bg-well aria-pressed:bg-brand-soft aria-pressed:text-brand-dark min-h-9 rounded-[10px] px-3 font-medium"
        >
          {option.label}
        </button>
      ))}
    </div>
  );
}
