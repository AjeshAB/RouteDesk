"use client";

import { Bell } from "lucide-react";
import Link from "next/link";

import { useAlerts } from "./use-alerts";

/** Opens the alerts, and shows how many are new. */
export function AlertBell() {
  const unread = useAlerts({ only_open: true, page_size: 1 }).data?.unread ?? 0;
  return (
    <Link
      href="/operations/alerts"
      aria-label={unread > 0 ? `Alerts, ${unread} new` : "Alerts"}
      title="Alerts"
      className="text-ink-soft hover:bg-well relative grid size-11 shrink-0 place-items-center rounded-[10px] lg:size-9"
    >
      <Bell size={18} aria-hidden />
      {unread > 0 && (
        <span
          aria-hidden
          className="bg-bad text-on-bad absolute -top-0.5 -right-0.5 min-w-4.5 rounded-full px-1 text-center text-xs font-semibold"
        >
          {unread > 99 ? "99+" : unread}
        </span>
      )}
    </Link>
  );
}
