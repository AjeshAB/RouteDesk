"use client";

import { useQueryClient } from "@tanstack/react-query";
import Link from "next/link";
import type { MouseEvent, ReactNode } from "react";

import { useCan } from "@/features/auth/current-user-provider";

import { openTicketPeek } from "./ticket-peek-address";
import { ticketQuery } from "./use-ticket";

interface TicketLinkProps {
  id: string;
  children: ReactNode;
}

/**
 * A link to a ticket in a list. A plain click opens the ticket over the list,
 * as in Jira, so that people keep their place. A click with Ctrl, Cmd or the
 * middle button still opens the full page, in a new tab.
 *
 * The ticket starts loading when the pointer or the keyboard comes to the
 * link, so that it is mostly there by the time of the click.
 */
export function TicketLink({ id, children }: TicketLinkProps) {
  const client = useQueryClient();
  // Without it the panel stays shut, and the full page explains why.
  const canView = useCan("tickets.view");
  // Loads it once, and again only if it is older than the page refreshes it.
  const load = () => {
    void client.prefetchQuery({ ...ticketQuery(id), staleTime: 10_000 });
  };

  function open(event: MouseEvent<HTMLAnchorElement>) {
    const isPlain =
      event.button === 0 &&
      !event.metaKey &&
      !event.ctrlKey &&
      !event.shiftKey &&
      !event.altKey;
    if (!isPlain || !canView || event.defaultPrevented) return;
    event.preventDefault();
    openTicketPeek(id);
  }

  return (
    <Link
      href={`/operations/tickets/${id}`}
      // The click opens the ticket over the list, so the full page is rarely
      // needed, and a long list would otherwise ask for one per row.
      prefetch={false}
      onClick={open}
      onPointerEnter={canView ? load : undefined}
      onFocus={canView ? load : undefined}
      className="text-brand font-semibold underline-offset-4 hover:underline"
    >
      {children}
    </Link>
  );
}
