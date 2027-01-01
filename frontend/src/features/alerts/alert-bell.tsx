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
      className="text-ink-soft inline-flex min-h-11 items-center gap-2 font-medium underline-offset-4 hover:underline"
    >
      <Bell size={18} aria-hidden />
      Alerts
      {unread > 0 && (
        <span className="bg-bad text-on-bad rounded-full px-2 text-sm font-semibold">
          {unread}
          <span className="sr-only"> new</span>
        </span>
      )}
    </Link>
  );
}
