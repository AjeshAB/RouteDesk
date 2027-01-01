"use client";

import type { MonitoringStatus, MonitorSummary } from "@/lib/api/generated";

import { STATUS_ORDER, STATUSES } from "./statuses";

interface StatusTabsProps {
  summary: MonitorSummary | undefined;
  /** The chosen status, or nothing for all links. */
  value: MonitoringStatus | "";
  onChange: (status: MonitoringStatus | "") => void;
}

const COLOURS = {
  bad: "bg-bad-mark",
  warn: "bg-warn-mark",
  good: "bg-good-mark",
  neutral: "bg-line-strong",
};

/** How many links there are of each status. Pressing one shows only those. */
export function StatusTabs({ summary, value, onChange }: StatusTabsProps) {
  return (
    <div
      role="group"
      aria-label="Show links by status"
      className="grid grid-cols-2 gap-2 sm:grid-cols-3 xl:grid-cols-5"
    >
      {STATUS_ORDER.map((status) => {
        const { label, tone, meaning } = STATUSES[status];
        const isChosen = value === status;
        return (
          <button
            key={status}
            type="button"
            aria-pressed={isChosen}
            onClick={() => onChange(isChosen ? "" : status)}
            className="rounded-panel border-line bg-panel hover:bg-well aria-pressed:border-brand aria-pressed:ring-brand flex flex-col items-start border px-4 py-2 text-left aria-pressed:ring-1"
          >
            <span className="flex items-center gap-2 font-medium">
              <span
                aria-hidden
                className={`size-2.5 rounded-full ${COLOURS[tone]}`}
              />
              {label}
            </span>
            <span className="block text-2xl font-semibold tracking-tight [font-variant-numeric:normal]">
              {summary?.[status] ?? "–"}
            </span>
            <span className="text-ink-muted hidden text-sm sm:block">
              {meaning}
            </span>
          </button>
        );
      })}
    </div>
  );
}
