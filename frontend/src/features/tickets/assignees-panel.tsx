"use client";

import { useState } from "react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Panel } from "@/components/ui/panel";
import { useCan, useCurrentUser } from "@/features/auth/current-user-provider";
import type { Ticket } from "@/lib/api/generated";

import { AssignDialog } from "./assign-dialog";
import { Followers } from "./followers";
import { useAssignTicket } from "./use-assign-ticket";

/** Who works on a ticket. Anyone can take a free one, and leads can assign it. */
export function AssigneesPanel({ ticket }: { ticket: Ticket }) {
  const me = useCurrentUser().id;
  const assign = useAssignTicket(ticket.id);
  const canEdit = useCan("tickets.edit");
  const canAssign = useCan("tickets.assign");
  const [isChoosing, setIsChoosing] = useState(false);
  const ids = ticket.assignees.map((person) => person.id);
  return (
    <Panel title="Assigned to">
      <p className="text-ink-muted">{ticket.team_name ?? "No team"}</p>
      {ticket.assignees.length === 0 && <p>Nobody yet.</p>}
      {ticket.assignees.length > 0 && (
        <ul className="font-medium">
          {ticket.assignees.map((person) => (
            <li key={person.id}>{person.full_name}</li>
          ))}
        </ul>
      )}
      <ErrorAlert error={assign.error} />
      <div className="flex flex-wrap gap-2">
        {canEdit && ids.length === 0 && (
          <Button
            look="primary"
            isBusy={assign.isPending}
            onClick={() => assign.mutate([me])}
          >
            Take it
          </Button>
        )}
        {canEdit && ids.includes(me) && (
          <Button
            isBusy={assign.isPending}
            onClick={() => assign.mutate(ids.filter((id) => id !== me))}
          >
            Step back
          </Button>
        )}
        {canAssign && (
          <Button onClick={() => setIsChoosing(true)}>Assign</Button>
        )}
      </div>
      <Followers ticket={ticket} />
      {isChoosing && (
        <AssignDialog ticket={ticket} onClose={() => setIsChoosing(false)} />
      )}
    </Panel>
  );
}
