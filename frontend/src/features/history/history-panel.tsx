"use client";

import { Panel } from "@/components/ui/panel";
import { useCurrentUser } from "@/features/auth/current-user-provider";

import { HistoryList, type HistoryPanelProps } from "./history-list";

/** Who changed a record, and what. Customers do not get this. */
export function HistoryPanel(props: HistoryPanelProps) {
  const isStaff = useCurrentUser().portal === "operations";
  if (!isStaff) return null;
  return (
    <Panel title="History">
      <HistoryList {...props} />
    </Panel>
  );
}
