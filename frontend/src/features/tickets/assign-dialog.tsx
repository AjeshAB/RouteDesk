"use client";

import { useState } from "react";

import { ErrorAlert } from "@/components/ui/error-alert";
import { FormDialog } from "@/components/ui/form-dialog";
import { Loading } from "@/components/ui/loading";
import { OptionCheckboxes } from "@/components/ui/option-checkboxes";
import type { Ticket } from "@/lib/api/generated";

import { useAssignTicket } from "./use-assign-ticket";
import { useTicketCandidates } from "./use-ticket-candidates";

/** Ticks the people who work on a ticket, with how busy each of them is. */
export function AssignDialog({
  ticket,
  onClose,
}: {
  ticket: Ticket;
  onClose: () => void;
}) {
  const candidates = useTicketCandidates(ticket.id);
  const assign = useAssignTicket(ticket.id);
  const [ids, setIds] = useState(ticket.assignees.map((person) => person.id));
  const people = (candidates.data ?? []).map((person) => ({
    id: person.id,
    name: `${person.full_name} (open tickets: ${person.open_ticket_count})`,
  }));
  // Someone who took the ticket can be from another team.
  const others = ticket.assignees
    .filter((person) => people.every(({ id }) => id !== person.id))
    .map((person) => ({ id: person.id, name: person.full_name }));
  return (
    <FormDialog
      title={`Assign ${ticket.code}`}
      submitLabel="Assign"
      isBusy={assign.isPending}
      isIncomplete={!candidates.data}
      error={assign.error}
      onSubmit={() => assign.mutate(ids, { onSuccess: onClose })}
      onClose={onClose}
    >
      <ErrorAlert error={candidates.error} />
      {candidates.isPending && <Loading />}
      {candidates.data && people.length + others.length === 0 && (
        <p>
          Nobody in this team can see tickets. Add people to the team first.
        </p>
      )}
      {candidates.data && (
        <OptionCheckboxes
          legend={ticket.team_name ?? "Staff"}
          options={[...people, ...others]}
          value={ids}
          onChange={setIds}
        />
      )}
    </FormDialog>
  );
}
