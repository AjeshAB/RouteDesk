"use client";

import { useState } from "react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { ApiError } from "@/lib/api/api-error";
import type { Ticket, TicketEntryInput } from "@/lib/api/generated";

import { EntryFields } from "./entry-fields";
import { useSaveEntry } from "./use-save-entry";

const EMPTY: TicketEntryInput = { body: "" };

/** Writes a note, call, visit or reply at the top of the timeline. */
export function EntryForm({ ticket }: { ticket: Ticket }) {
  const save = useSaveEntry(ticket.id);
  const [entry, setEntry] = useState(EMPTY);
  const error = save.error ? ApiError.from(save.error) : null;
  return (
    <form
      onSubmit={(event) => {
        event.preventDefault();
        save.mutate(entry, { onSuccess: () => setEntry(EMPTY) });
      }}
      className="flex flex-col gap-4"
    >
      <EntryFields
        value={entry}
        ticketId={ticket.id}
        canReply={ticket.is_for_customer && !ticket.merged_into_id}
        errors={error?.fields ?? {}}
        onChange={setEntry}
      />
      <ErrorAlert error={error} />
      <div className="flex justify-end">
        <Button type="submit" look="primary" isBusy={save.isPending}>
          {entry.is_public ? "Send reply" : "Add to timeline"}
        </Button>
      </div>
    </form>
  );
}
