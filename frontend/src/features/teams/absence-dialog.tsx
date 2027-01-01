"use client";

import { useState } from "react";

import { FormDialog } from "@/components/ui/form-dialog";
import { TextField } from "@/components/ui/text-field";
import { ApiError } from "@/lib/api/api-error";

import { useSetStaffAbsence } from "./use-set-staff-absence";

interface AbsenceDialogProps {
  /** Leave out the name for yourself. */
  person: { id: string; name?: string };
  onClose: () => void;
}

/** Asks until when somebody is away. */
export function AbsenceDialog({ person, onClose }: AbsenceDialogProps) {
  const save = useSetStaffAbsence(person.id);
  const [backAt, setBackAt] = useState("");
  const error = save.error ? ApiError.from(save.error) : null;
  return (
    <FormDialog
      title={person.name ? `${person.name} is away` : "You are away"}
      submitLabel="Save"
      isBusy={save.isPending}
      error={error}
      onSubmit={() =>
        save.mutate(
          {
            is_away: true,
            back_at: backAt ? new Date(backAt).toISOString() : null,
          },
          { onSuccess: onClose },
        )
      }
      onClose={onClose}
    >
      <p className="text-ink-muted">
        Teams that share out tickets by themselves leave {person.name ?? "you"}{" "}
        out until then. Tickets that are assigned already stay.
      </p>
      <TextField
        label="Back on"
        hint="Leave empty if you do not know yet."
        type="datetime-local"
        error={error?.fields.back_at}
        value={backAt}
        onChange={setBackAt}
      />
    </FormDialog>
  );
}
