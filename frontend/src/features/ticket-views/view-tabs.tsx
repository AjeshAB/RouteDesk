"use client";

import { Lock } from "lucide-react";

import { Select } from "@/components/ui/select";
import type { TicketView } from "@/lib/api/generated";

interface ViewTabsProps {
  views: TicketView[];
  /** Id of the open view. */
  current: string;
  onOpen: (id: string) => void;
}

/** Every saved view, one click away. A drop-down list on a phone. */
export function ViewTabs({ views, current, onOpen }: ViewTabsProps) {
  return (
    <>
      <Select
        aria-label="View"
        className="flex-1 sm:hidden"
        options={views.map(({ id, name }) => ({ value: id, label: name }))}
        value={current}
        onChange={onOpen}
      />
      <nav aria-label="Views" className="hidden flex-wrap gap-1.5 sm:flex">
        {views.map((view) => (
          <button
            key={view.id}
            type="button"
            aria-current={view.id === current ? "true" : undefined}
            onClick={() => onOpen(view.id)}
            className="rounded-control text-ink-soft hover:bg-panel aria-[current=true]:bg-brand-soft aria-[current=true]:text-brand-dark inline-flex min-h-10 items-center gap-1.5 px-3.5 font-medium"
          >
            {!view.is_shared && <Lock size={14} aria-label="Only for you:" />}
            {view.name}
          </button>
        ))}
      </nav>
    </>
  );
}
