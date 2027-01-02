"use client";

import { Maximize2 } from "lucide-react";
import Link from "next/link";
import { useEffect } from "react";

import { CopyLinkButton } from "@/components/ui/copy-link-button";
import { ICON_BUTTON_LOOK } from "@/components/ui/icon-button-look";
import { SidePanel } from "@/components/ui/side-panel";
import { useCan } from "@/features/auth/current-user-provider";
import { useAddressQuery } from "@/lib/use-address-query";

import {
  closeTicketPeek,
  forgetTicketPeek,
  TICKET_PARAM,
} from "./ticket-peek-address";
import { TicketView } from "./ticket-view";
import { useTicket } from "./use-ticket";

/**
 * The ticket named in the address as `?ticket=…`, in a wide panel over any
 * page of the operations portal, as in Jira. Lists open it with `TicketLink`,
 * so that people keep their place and filters.
 *
 * Its address can be shared: it opens the same page with the ticket on top.
 * The full page of the ticket is one click away.
 */
export function TicketPeek() {
  const id = useAddressQuery().get(TICKET_PARAM);
  const canView = useCan("tickets.view");

  // Once the ticket is gone from the address, by "back" or by following a
  // link, closing has nothing left to undo.
  useEffect(() => {
    if (!id) forgetTicketPeek();
  }, [id]);

  if (!id || !canView) return null;
  return <OpenTicket key={id} id={id} />;
}

function OpenTicket({ id }: { id: string }) {
  const { data: ticket } = useTicket(id);
  const page = `/operations/tickets/${id}`;
  return (
    <SidePanel
      title={ticket?.code ?? "Ticket"}
      width="wide"
      onClose={closeTicketPeek}
      actions={
        <>
          <CopyLinkButton path={page} label="Copy link to this ticket" />
          <Link
            href={page}
            aria-label="Open the full page"
            title="Open the full page"
            className={ICON_BUTTON_LOOK}
          >
            <Maximize2 size={17} aria-hidden />
          </Link>
        </>
      }
    >
      <div className="py-2">
        <TicketView id={id} place="panel" />
      </div>
    </SidePanel>
  );
}
