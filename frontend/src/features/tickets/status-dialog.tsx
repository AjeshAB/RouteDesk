"use client";

import { useState } from "react";

import { FormDialog } from "@/components/ui/form-dialog";
import { TextAreaField } from "@/components/ui/text-area-field";
import { DetailInput } from "@/features/fields/detail-input";
import { ApiError } from "@/lib/api/api-error";
import type {
  Details,
  RecordField,
  Ticket,
  TicketStatus,
} from "@/lib/api/generated";

import { useChangeTicketStatus } from "./use-change-ticket-status";

interface StatusDialogProps {
  ticket: Ticket;
  /** The status that the ticket will have. */
  status: TicketStatus;
  /** Details that the status insists on and the ticket does not have. */
  missing: RecordField[];
  onClose: () => void;
}

/** Asks for what a status insists on before a ticket gets it. */
export function StatusDialog({
  ticket,
  status,
  missing,
  onClose,
}: StatusDialogProps) {
  const change = useChangeTicketStatus(ticket.id);
  // Kept from the start, so that the form stays while the ticket reloads.
  const [shown] = useState({ from: ticket.status_id, missing });
  const [note, setNote] = useState("");
  const [details, setDetails] = useState<Details>({});
  const error = change.error ? ApiError.from(change.error) : null;
  return (
    <FormDialog
      title={`Change to ${status.name}`}
      submitLabel={`Change to ${status.name}`}
      isBusy={change.isPending}
      error={error}
      onSubmit={() =>
        change.mutate(
          {
            from_status_id: shown.from,
            to_status_id: status.id,
            note: note || null,
            details,
          },
          { onSuccess: onClose },
        )
      }
      onClose={onClose}
    >
      {shown.missing.map((field) => (
        <DetailInput
          key={field.key}
          field={field}
          value={details[field.key]}
          error={error?.fields[field.key]}
          onChange={(value) => setDetails({ ...details, [field.key]: value })}
        />
      ))}
      <TextAreaField
        label={status.requires_note ? "Note" : "Note (optional)"}
        hint="Only staff can see this."
        required={status.requires_note}
        error={error?.fields.note}
        value={note}
        onChange={setNote}
      />
    </FormDialog>
  );
}
