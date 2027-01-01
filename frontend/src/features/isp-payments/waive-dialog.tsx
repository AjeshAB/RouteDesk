"use client";

import { useState } from "react";

import { FormDialog } from "@/components/ui/form-dialog";
import { TextField } from "@/components/ui/text-field";
import { ApiError } from "@/lib/api/api-error";
import type { IspDue } from "@/lib/api/generated";
import { plural } from "@/lib/format/plural";

import { useWaiveIspDues } from "./use-waive-isp-dues";

/** Takes what was ticked off the list, because there is nothing to pay. */
export function WaiveDialog({
  dues,
  onClose,
  onWaived,
}: {
  dues: IspDue[];
  onClose: () => void;
  onWaived: () => void;
}) {
  const waive = useWaiveIspDues();
  const [reason, setReason] = useState("");
  const error = waive.error ? ApiError.from(waive.error) : null;
  return (
    <FormDialog
      title={`Nothing to pay for ${plural(dues.length, "item")}?`}
      submitLabel="Take off the list"
      isBusy={waive.isPending}
      error={error}
      onSubmit={() =>
        waive.mutate(
          {
            reason,
            periods: dues.map(({ charge_id, period_start, period_end }) => ({
              charge_id,
              period_start,
              period_end,
            })),
          },
          { onSuccess: onWaived },
        )
      }
      onClose={onClose}
    >
      <p>
        Use this for free months, or for what was paid before you used
        RouteDesk. Later periods stay on the list.
      </p>
      <TextField
        label="Reason"
        required
        error={error?.fields.reason}
        value={reason}
        onChange={setReason}
      />
    </FormDialog>
  );
}
