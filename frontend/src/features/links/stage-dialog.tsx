"use client";

import { FormDialog } from "@/components/ui/form-dialog";
import { TextAreaField } from "@/components/ui/text-area-field";
import { TextField } from "@/components/ui/text-field";
import { ApiError } from "@/lib/api/api-error";
import type { Stage, StageMove } from "@/lib/api/generated";
import { useFormState } from "@/lib/use-form-state";

import { useMoveLink } from "./use-move-link";

interface StageDialogProps {
  linkId: string;
  /** Stage on screen, so that two people cannot move a link at once. */
  from: Stage;
  move: StageMove;
  onClose: () => void;
}

/** Asks when and why before a link moves on. */
export function StageDialog({ linkId, from, move, onClose }: StageDialogProps) {
  const request = useMoveLink(linkId);
  const [values, setValue] = useFormState({ happened_on: "", note: "" });
  const error = request.error ? ApiError.from(request.error) : null;
  return (
    <FormDialog
      title={move.label}
      submitLabel={move.label}
      isBusy={request.isPending}
      error={error}
      onSubmit={() =>
        request.mutate(
          {
            from,
            to: move.to,
            happened_on: values.happened_on || null,
            note: values.note || null,
          },
          { onSuccess: onClose },
        )
      }
      onClose={onClose}
    >
      <TextField
        label="Date"
        hint="Leave empty for today."
        type="date"
        error={error?.fields.happened_on}
        value={values.happened_on}
        onChange={(day) => setValue("happened_on", day)}
      />
      <TextAreaField
        label={move.needs_note ? "Reason" : "Note"}
        hint="Only staff can see this."
        required={move.needs_note}
        error={error?.fields.note}
        value={values.note}
        onChange={(text) => setValue("note", text)}
      />
    </FormDialog>
  );
}
