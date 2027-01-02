"use client";

import { Bell } from "lucide-react";
import { usePathname } from "next/navigation";
import { useState } from "react";

import { AlertPanel } from "./alert-panel";
import { useAlerts } from "./use-alerts";

/**
 * Shows how many alerts are new, and opens them in a panel on the right. The
 * panel belongs to the page it was opened on, so it closes when you move on.
 */
export function AlertBell() {
  const unread = useAlerts({ only_open: true, page_size: 1 }).data?.unread ?? 0;
  const pathname = usePathname();
  const [openOn, setOpenOn] = useState<string | null>(null);
  const isOpen = openOn === pathname;
  return (
    <>
      <button
        type="button"
        aria-haspopup="dialog"
        aria-expanded={isOpen}
        aria-label={unread > 0 ? `Alerts, ${unread} new` : "Alerts"}
        title="Alerts"
        // Toasts about links that went down fly here (fly-to-bell.ts).
        data-alert-bell=""
        onClick={() => setOpenOn(pathname)}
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
      </button>
      {isOpen && <AlertPanel onClose={() => setOpenOn(null)} />}
    </>
  );
}
