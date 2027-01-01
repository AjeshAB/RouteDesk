"use client";

import { FormDialog } from "@/components/ui/form-dialog";
import { TextField } from "@/components/ui/text-field";
import { ApiError } from "@/lib/api/api-error";
import type { AlertOwner } from "@/lib/api/generated";
import { useFormState } from "@/lib/use-form-state";

import { useStartAlertPause } from "./use-start-alert-pause";

/** Asks until when alerts stay quiet, and why. */
export function AlertPauseDialog({
  owner,
  onClose,
}: {
  owner: AlertOwner;
  onClose: () => void;
}) {
  const start = useStartAlertPause(owner);
  const [values, setValue] = useFormState({ until: "", reason: "" });
  const error = start.error ? ApiError.from(start.error) : null;
  return (
    <FormDialog
      title="Pause alerts"
      submitLabel="Pause alerts"
      isBusy={start.isPending}
      error={error}
      onSubmit={() =>
        start.mutate(
          {
            // The input holds a local time without a zone.
            ends_at: new Date(values.until).toISOString(),
            reason: values.reason || null,
          },
          { onSuccess: onClose },
        )
      }
      onClose={onClose}
    >
      <p className="text-ink-muted">
        Nobody is told until the pause ends. What is still wrong then is sent at
        that moment.
      </p>
      <TextField
        label="Until"
        type="datetime-local"
        required
        error={error?.fields.ends_at}
        value={values.until}
        onChange={(until) => setValue("until", until)}
      />
      <TextField
        label="Reason"
        hint="For example: planned maintenance by the ISP."
        error={error?.fields.reason}
        value={values.reason}
        onChange={(reason) => setValue("reason", reason)}
      />
    </FormDialog>
  );
}
