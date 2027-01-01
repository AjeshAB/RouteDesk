"use client";

import { FormDialog } from "@/components/ui/form-dialog";
import { ApiError } from "@/lib/api/api-error";
import type { IspPaymentDetails } from "@/lib/api/generated";
import { useFormState } from "@/lib/use-form-state";

import { PaymentFields } from "./payment-fields";
import { paymentToValues, valuesToPayment } from "./payment-form";
import { useUpdateIspPayment } from "./use-update-isp-payment";

/** Corrects a payment. */
export function EditPaymentDialog({
  payment,
  onClose,
}: {
  payment: IspPaymentDetails;
  onClose: () => void;
}) {
  const save = useUpdateIspPayment(payment.id);
  const [values, setValue] = useFormState(paymentToValues(payment));
  const error = save.error ? ApiError.from(save.error) : null;
  return (
    <FormDialog
      title={`Payment to ${payment.isp_name}`}
      submitLabel="Save changes"
      isBusy={save.isPending}
      error={error}
      onSubmit={() =>
        save.mutate(valuesToPayment(values), { onSuccess: onClose })
      }
      onClose={onClose}
    >
      <PaymentFields
        currency={payment.currency}
        values={values}
        errors={error?.fields}
        onChange={setValue}
      />
    </FormDialog>
  );
}
