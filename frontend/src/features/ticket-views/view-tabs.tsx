"use client";

import { Lock } from "lucide-react";

import { Tabs } from "@/components/ui/tabs";
import type { TicketView } from "@/lib/api/generated";

interface ViewTabsProps {
  views: TicketView[];
  /** Id of the open view. */
  current: string;
  onOpen: (id: string) => void;
}

/** Every saved view, one click away. On a phone the tabs scroll sideways. */
export function ViewTabs({ views, current, onOpen }: ViewTabsProps) {
  return (
    <Tabs
      label="Views"
      look="pill"
      className="min-w-0 flex-1"
      tabs={views.map((view) => ({
        key: view.id,
        label: (
          <>
            {!view.is_shared && <Lock size={14} aria-label="Only for you:" />}
            {view.name}
          </>
        ),
      }))}
      value={current}
      onChange={onOpen}
    />
  );
}
