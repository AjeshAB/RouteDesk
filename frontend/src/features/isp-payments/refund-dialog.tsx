"use client";

import { useState } from "react";

import { FormDialog } from "@/components/ui/form-dialog";
import { MoneyField } from "@/components/ui/money-field";
import { SelectField } from "@/components/ui/select-field";
import { TextField } from "@/components/ui/text-field";
import { ApiError } from "@/lib/api/api-error";
import type {
  IspPaymentDetails,
  IspRefund,
  IspRefundStatus,
} from "@/lib/api/generated";
import { today } from "@/lib/format/date";
import { useFormState } from "@/lib/use-form-state";

import { REFUND_STATUSES } from "./refund-status";
import { useSaveIspRefund } from "./use-save-isp-refund";

/** Asks money back for a line of a payment, or says what became of it. */
export function RefundDialog({
  payment,
  refund,
  onClose,
}: {
  payment: IspPaymentDetails;
  /** The refund to change. Leave out to add one. */
  refund?: IspRefund;
  onClose: () => void;
}) {
  const save = useSaveIspRefund(payment.id, refund?.id);
  const [lineId, setLineId] = useState(
    refund?.line_id ?? payment.lines[0]?.id ?? "",
  );
  const line = payment.lines.find(({ id }) => id === lineId);
  const [values, setValue] = useFormState({
    status: refund?.status ?? ("requested" as IspRefundStatus),
    requested_on: refund?.requested_on ?? today(),
    amount: (refund?.amount ?? null) as number | null,
    reason: refund?.reason ?? "",
    settled_on: refund?.settled_on ?? "",
    reference: refund?.reference ?? "",
  });
  const error = save.error ? ApiError.from(save.error) : null;
  const isSettled = values.status !== "requested";

  return (
    <FormDialog
      title={refund ? "Edit refund" : "Add refund"}
      submitLabel={refund ? "Save changes" : "Add refund"}
      isBusy={save.isPending}
      error={error}
      onSubmit={() =>
        save.mutate(
          {
            lineId,
            refund: {
              ...values,
              amount: values.amount ?? 0,
              settled_on: isSettled ? values.settled_on || null : null,
            },
          },
          { onSuccess: onClose },
        )
      }
      onClose={onClose}
    >
      {refund || payment.lines.length === 1 ? (
        <p>{line && `For ${line.description}, ${line.place}`}</p>
      ) : (
        <SelectField
          label="For"
          error={error?.fields.line_id}
          options={payment.lines.map(({ id, description, place }) => ({
            value: id,
            label: `${description}, ${place}`,
          }))}
          value={lineId}
          onChange={setLineId}
        />
      )}
      <MoneyField
        label="Amount, with tax"
        required
        error={error?.fields.amount}
        value={values.amount}
        onChange={(amount) => setValue("amount", amount)}
      />
      <TextField
        label="Reason"
        hint="Such as: the link was not feasible."
        required
        error={error?.fields.reason}
        value={values.reason}
        onChange={(reason) => setValue("reason", reason)}
      />
      <TextField
        label="Asked for on"
        type="date"
        required
        error={error?.fields.requested_on}
        value={values.requested_on}
        onChange={(day) => setValue("requested_on", day)}
      />
      <SelectField
        label="Status"
        options={Object.entries(REFUND_STATUSES).map(([value, { label }]) => ({
          value,
          label,
        }))}
        value={values.status}
        onChange={(status) => setValue("status", status as IspRefundStatus)}
      />
      {isSettled && (
        <TextField
          label={values.status === "received" ? "Received on" : "Refused on"}
          type="date"
          required
          error={error?.fields.settled_on}
          value={values.settled_on}
          onChange={(day) => setValue("settled_on", day)}
        />
      )}
      <TextField
        label="Reference"
        hint="Transaction or complaint number."
        error={error?.fields.reference}
        value={values.reference}
        onChange={(text) => setValue("reference", text)}
      />
    </FormDialog>
  );
}
