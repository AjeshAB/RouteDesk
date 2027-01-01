"use client";

import { useState } from "react";

import { FormDialog } from "@/components/ui/form-dialog";
import { ApiError } from "@/lib/api/api-error";
import type { TicketEntry, TicketEntryInput } from "@/lib/api/generated";

import { EntryFields } from "./entry-fields";
import { useSaveEntry } from "./use-save-entry";

interface EntryDialogProps {
  ticketId: string;
  entry: TicketEntry;
  onClose: () => void;
}

/** Corrects what one wrote. */
export function EntryDialog({ ticketId, entry, onClose }: EntryDialogProps) {
  const save = useSaveEntry(ticketId, entry.id);
  const [value, setValue] = useState<TicketEntryInput>({
    type_id: entry.type_id,
    body: entry.body,
    is_public: entry.is_public,
    duration_minutes: entry.duration_minutes,
  });
  const error = save.error ? ApiError.from(save.error) : null;
  return (
    <FormDialog
      title="Correct this entry"
      submitLabel="Save changes"
      isBusy={save.isPending}
      error={error}
      onSubmit={() => save.mutate(value, { onSuccess: onClose })}
      onClose={onClose}
    >
      <p className="text-ink-muted">
        The timeline keeps the old text as well.
        {entry.is_public && " The customer sees the new text."}
      </p>
      <EntryFields
        value={value}
        errors={error?.fields ?? {}}
        onChange={setValue}
      />
    </FormDialog>
  );
}
