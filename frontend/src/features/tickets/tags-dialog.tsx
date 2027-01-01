"use client";

import { useState } from "react";

import { FormDialog } from "@/components/ui/form-dialog";
import { ListField } from "@/components/ui/list-field";
import { OptionCheckboxes } from "@/components/ui/option-checkboxes";
import { ApiError } from "@/lib/api/api-error";
import type { Ticket } from "@/lib/api/generated";

import { useSetTicketTags } from "./use-set-ticket-tags";
import { useTicketTags } from "./use-ticket-tags";

/** Ticks tags that are in use and adds new ones. */
export function TagsDialog({
  ticket,
  onClose,
}: {
  ticket: Ticket;
  onClose: () => void;
}) {
  const save = useSetTicketTags(ticket.id);
  const known = useTicketTags().data ?? ticket.tags;
  const [ticked, setTicked] = useState(ticket.tags);
  const [added, setAdded] = useState<string[]>([]);
  const error = save.error ? ApiError.from(save.error) : null;
  return (
    <FormDialog
      title={`Tags of ${ticket.code}`}
      submitLabel="Save tags"
      isBusy={save.isPending}
      error={error}
      onSubmit={() =>
        save.mutate([...ticked, ...added], { onSuccess: onClose })
      }
      onClose={onClose}
    >
      {known.length > 0 && (
        <OptionCheckboxes
          legend="Tags in use"
          options={known.map((tag) => ({ id: tag, name: tag }))}
          value={ticked}
          onChange={setTicked}
        />
      )}
      <ListField
        label="New tags"
        hint="For example: VIP, road works. Put a comma between two tags."
        error={error?.fields.tags}
        value={added}
        onChange={setAdded}
      />
    </FormDialog>
  );
}
