"use client";

import { ChevronDown } from "lucide-react";

import { Checkbox } from "./checkbox";
import { POPUP_LOOK } from "./popup-look";
import type { SelectOption } from "./select-option";
import { CONTROL_LOOK } from "./text-input";
import { usePopup } from "./use-popup";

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
  const { isOpen, triggerProps, popupProps } = usePopup({
    onOpened: (popup) => popup.querySelector("input")?.focus(),
  });
  const chosen = value.map(
    (item) => options.find((option) => option.value === item)?.label ?? item,
  );
  return (
    <div className="relative w-full min-w-0">
      <button
        type="button"
        aria-haspopup="dialog"
        aria-label={`${label}: ${chosen.join(", ") || placeholder}`}
        {...triggerProps}
        className={`${CONTROL_LOOK} flex items-center justify-between gap-2 text-left`}
      >
        <span
          className={chosen.length ? "truncate" : "text-ink-muted truncate"}
        >
          {chosen.join(", ") || placeholder}
        </span>
        <ChevronDown
          size={16}
          aria-hidden
          className="text-ink-muted shrink-0"
        />
      </button>
      <div
        role="dialog"
        aria-label={label}
        {...popupProps}
        className={`${POPUP_LOOK} px-3`}
      >
        {isOpen && options.length === 0 && (
          <p className="text-ink-muted py-2">There is nothing to choose yet.</p>
        )}
        {isOpen &&
          options.map((option) => (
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
    </div>
  );
}
