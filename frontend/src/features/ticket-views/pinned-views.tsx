"use client";

import Link from "next/link";
import { usePathname, useSearchParams } from "next/navigation";

import { useTicketViews } from "./use-ticket-views";

/** The views that a person keeps in the sidebar, below "Tickets". */
export function PinnedViews({ onOpen }: { onOpen: () => void }) {
  const pathname = usePathname();
  const current = useSearchParams().get("view");
  const pinned = (useTicketViews().data ?? []).filter((view) => view.is_pinned);
  return pinned.map((view) => (
    <Link
      key={view.id}
      href={`/operations/tickets?view=${view.id}`}
      aria-current={
        pathname === "/operations/tickets" && current === view.id
          ? "page"
          : undefined
      }
      onClick={onOpen}
      className="rounded-control text-ink-soft hover:bg-well aria-[current=page]:bg-well aria-[current=page]:text-ink flex min-h-9 items-center truncate pr-3 pl-11 aria-[current=page]:font-semibold"
    >
      {view.name}
    </Link>
  ));
}
