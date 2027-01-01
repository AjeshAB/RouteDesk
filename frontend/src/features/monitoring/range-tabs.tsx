"use client";

import type { AnalyticsRange } from "@/lib/api/generated";

import { RANGES } from "./ranges";

/** Chooses how far all figures on the page look back. */
export function RangeTabs({
  ranges = RANGES,
  value,
  onChange,
}: {
  /** Leave out to offer all of them. */
  ranges?: typeof RANGES;
  value: AnalyticsRange;
  onChange: (range: AnalyticsRange) => void;
}) {
  return (
    <div
      role="group"
      aria-label="Time"
      className="border-line bg-panel rounded-control flex w-fit flex-wrap gap-1 border p-1"
    >
      {ranges.map((range) => (
        <button
          key={range.value}
          type="button"
          aria-pressed={range.value === value}
          onClick={() => onChange(range.value)}
          className="text-ink-soft hover:bg-well aria-pressed:bg-ink min-h-9 rounded-[10px] px-3 font-medium aria-pressed:text-white"
        >
          {range.label}
        </button>
      ))}
    </div>
  );
}
