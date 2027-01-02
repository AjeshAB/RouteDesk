"use client";

import { Hand, UserMinus, UserPlus } from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { useCan, useCurrentUser } from "@/features/auth/current-user-provider";
import type { Ticket } from "@/lib/api/generated";

import { AssignDialog } from "./assign-dialog";
import { useAssignTicket } from "./use-assign-ticket";

/**
 * Who works on a ticket, with small buttons to take it, step back or assign
 * it. Anyone can take a free one, and leads can assign it.
 */
export function AssigneesValue({ ticket }: { ticket: Ticket }) {
  const me = useCurrentUser().id;
  const assign = useAssignTicket(ticket.id);
  const canEdit = useCan("tickets.edit");
  const canAssign = useCan("tickets.assign");
  const [isChoosing, setIsChoosing] = useState(false);
  const ids = ticket.assignees.map((person) => person.id);
  return (
    <div className="flex flex-col gap-1.5">
      {ticket.assignees.length === 0 ? (
        <p className="text-ink-muted font-normal">Nobody yet</p>
      ) : (
        <ul>
          {ticket.assignees.map((person) => (
            <li key={person.id}>
              {person.full_name}
              {person.id === me && (
                <span className="text-ink-muted font-normal"> (you)</span>
              )}
            </li>
          ))}
        </ul>
      )}
      {(canEdit || canAssign) && (
        <div className="-ml-3 flex flex-wrap gap-1">
          {canEdit && ids.length === 0 && (
            <Button
              icon={Hand}
              look="quiet"
              size="small"
              isBusy={assign.isPending}
              onClick={() => assign.mutate([me])}
            >
              Take it
            </Button>
          )}
          {canEdit && ids.includes(me) && (
            <Button
              icon={UserMinus}
              look="quiet"
              size="small"
              isBusy={assign.isPending}
              onClick={() => assign.mutate(ids.filter((id) => id !== me))}
            >
              Step back
            </Button>
          )}
          {canAssign && (
            <Button
              icon={UserPlus}
              look="quiet"
              size="small"
              onClick={() => setIsChoosing(true)}
            >
              Assign
            </Button>
          )}
        </div>
      )}
      <ErrorAlert error={assign.error} />
      {isChoosing && (
        <AssignDialog ticket={ticket} onClose={() => setIsChoosing(false)} />
      )}
    </div>
  );
}
