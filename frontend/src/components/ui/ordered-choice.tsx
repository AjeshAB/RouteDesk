"use client";

import { ArrowDown, ArrowUp } from "lucide-react";

import { Checkbox } from "./checkbox";
import type { SelectOption } from "./select-option";

interface OrderedChoiceProps {
  legend: string;
  /** Everything there is, in the order in which it is offered. */
  options: SelectOption[];
  /** The ticked entries, in their own order. */
  value: string[];
  onChange: (value: string[]) => void;
}

/** Ticks entries of a list and puts the ticked ones in order. */
export function OrderedChoice({
  legend,
  options,
  value,
  onChange,
}: OrderedChoiceProps) {
  const ticked = value.flatMap(
    (item) => options.find((option) => option.value === item) ?? [],
  );
  const others = options.filter((option) => !value.includes(option.value));
  const move = (index: number, by: number) => {
    const next = ticked.map((option) => option.value);
    next.splice(index + by, 0, ...next.splice(index, 1));
    onChange(next);
  };
  const arrow = (index: number, by: -1 | 1, label: string) => {
    const Icon = by < 0 ? ArrowUp : ArrowDown;
    return (
      <button
        type="button"
        aria-label={`Move ${label} ${by < 0 ? "up" : "down"}`}
        disabled={index + by < 0 || index + by >= ticked.length}
        onClick={() => move(index, by)}
        className="rounded-control hover:bg-well grid size-9 place-items-center disabled:opacity-30"
      >
        <Icon size={16} aria-hidden />
      </button>
    );
  };
  return (
    <fieldset>
      <legend className="font-medium">{legend}</legend>
      <ul className="max-h-72 overflow-y-auto">
        {ticked.map((option, index) => (
          <li key={option.value} className="flex items-center gap-1">
            <div className="min-w-0 flex-1">
              <Checkbox
                label={option.label}
                isChecked
                onChange={() =>
                  onChange(value.filter((item) => item !== option.value))
                }
              />
            </div>
            {arrow(index, -1, option.label)}
            {arrow(index, 1, option.label)}
          </li>
        ))}
        {others.map((option) => (
          <li key={option.value}>
            <Checkbox
              label={option.label}
              isChecked={false}
              onChange={() => onChange([...value, option.value])}
            />
          </li>
        ))}
      </ul>
    </fieldset>
  );
}
