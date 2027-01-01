"use client";

import { useState } from "react";

import { FormDialog } from "@/components/ui/form-dialog";
import { TextField } from "@/components/ui/text-field";
import { ApiError } from "@/lib/api/api-error";

import { useRejectIspPayment } from "./use-reject-isp-payment";

/** Notes that a payment does not count. */
export function RejectDialog({
  paymentId,
  onClose,
}: {
  paymentId: string;
  onClose: () => void;
}) {
  const reject = useRejectIspPayment(paymentId);
  const [reason, setReason] = useState("");
  const error = reject.error ? ApiError.from(reject.error) : null;
  return (
    <FormDialog
      title="Reject this payment?"
      submitLabel="Reject payment"
      isBusy={reject.isPending}
      error={error}
      onSubmit={() => reject.mutate(reason, { onSuccess: onClose })}
      onClose={onClose}
    >
      <p>
        What it was for is due again. You cannot undo this, but you can record
        the payment again.
      </p>
      <TextField
        label="Reason"
        hint="Such as: the bank sent it back."
        required
        error={error?.fields.reason}
        value={reason}
        onChange={setReason}
      />
    </FormDialog>
  );
}
