"use client";

import { Merge, Pencil } from "lucide-react";

import { Badge } from "@/components/ui/badge";
import { ButtonLink } from "@/components/ui/button";
import { MoreMenu } from "@/components/ui/more-menu";
import { useCan } from "@/features/auth/current-user-provider";
import type { Ticket } from "@/lib/api/generated";

import { BoostButton } from "./boost-button";
import { TicketIcon } from "./ticket-icon";
import { useDeleteTicket } from "./use-delete-ticket";

interface TicketHeaderProps {
  ticket: Ticket;
  /** `panel` when the ticket lies over a list, with a smaller title. */
  place: "page" | "panel";
  onMerge: () => void;
  onDeleted: () => void;
}

/** Type, number and subject of a ticket, with Edit and the rarer actions. */
export function TicketHeader({
  ticket,
  place,
  onMerge,
  onDeleted,
}: TicketHeaderProps) {
  const removal = useDeleteTicket(ticket.id);
  const canEdit = useCan("tickets.edit");
  const canDelete = useCan("tickets.delete");
  const Title = place === "page" ? "h1" : "h2";
  return (
    <div
      className={`flex flex-wrap items-start justify-between gap-x-4 gap-y-2 ${place === "page" ? "px-1 pt-1" : ""}`}
    >
      <div className="min-w-0 flex-1">
        <p className="text-ink-muted flex flex-wrap items-center gap-x-1.5 text-sm">
          <TicketIcon name={ticket.type_icon} />
          {ticket.type_name}
          <span aria-hidden>·</span>
          <span className="font-medium">{ticket.code}</span>
        </p>
        <Title
          className={`font-semibold tracking-tight break-words ${place === "page" ? "text-2xl" : "text-xl"}`}
        >
          {ticket.subject}
        </Title>
      </div>
      <div className="flex flex-wrap items-center gap-2">
        {ticket.awaits_reply && (
          <Badge tone="warn">Customer waits for an answer</Badge>
        )}
        <MoreMenu
          label="More for this ticket"
          items={
            canEdit && !ticket.merged_into_id
              ? [
                  {
                    label: "Merge into another ticket",
                    icon: Merge,
                    onSelect: onMerge,
                  },
                ]
              : []
          }
          deletion={
            canDelete && {
              noun: "ticket",
              name: ticket.code,
              removal,
              onDeleted,
              children:
                "Its timeline and files are removed too. To keep them, close the ticket instead.",
            }
          }
        />
        {!ticket.merged_into_id && ticket.status_group !== "resolved" && (
          <BoostButton ticket={ticket} />
        )}
        {canEdit && (
          <ButtonLink
            icon={Pencil}
            look="primary"
            href={`/operations/tickets/${ticket.id}/edit`}
          >
            Edit
          </ButtonLink>
        )}
      </div>
    </div>
  );
}
