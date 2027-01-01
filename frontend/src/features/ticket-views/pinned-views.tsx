"use client";

import { Pin } from "lucide-react";
import Link from "next/link";
import { usePathname } from "next/navigation";

import { useAddressQuery } from "@/lib/use-address-query";

import { useTicketViews } from "./use-ticket-views";

/** The views that a person keeps in the menu, below the pages for tickets. */
export function PinnedViews({ onOpen }: { onOpen?: () => void }) {
  const pathname = usePathname();
  const current = useAddressQuery().get("view");
  const pinned = (useTicketViews().data ?? []).filter((view) => view.is_pinned);
  if (pinned.length === 0) return null;
  return (
    <>
      <li className="text-ink-muted px-2.5 pt-2 pb-1 text-xs font-medium">
        Pinned views
      </li>
      {pinned.map((view) => (
        <li key={view.id}>
          <Link
            href={`/operations/tickets?view=${view.id}`}
            aria-current={
              pathname === "/operations/tickets" && current === view.id
                ? "page"
                : undefined
            }
            onClick={onOpen}
            className="text-ink-soft hover:bg-well aria-[current=page]:text-brand-dark flex min-h-11 items-center gap-3 rounded-[10px] px-2.5 font-medium aria-[current=page]:font-semibold lg:min-h-9"
          >
            <Pin size={18} className="shrink-0" aria-hidden />
            <span className="truncate">{view.name}</span>
          </Link>
        </li>
      ))}
    </>
  );
}
