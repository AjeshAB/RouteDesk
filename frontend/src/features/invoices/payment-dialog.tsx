"use client";

import { FormDialog } from "@/components/ui/form-dialog";
import { MoneyField } from "@/components/ui/money-field";
import { SelectField } from "@/components/ui/select-field";
import { TextField } from "@/components/ui/text-field";
import { ApiError } from "@/lib/api/api-error";
import type { Invoice, PaymentMethod } from "@/lib/api/generated";
import { today } from "@/lib/format/date";
import { formatMoney } from "@/lib/format/money";
import { useFormState } from "@/lib/use-form-state";

import { PAYMENT_METHODS } from "./payment-methods";
import { useAddPayment } from "./use-add-payment";

/** Records money that arrived for an invoice. */
export function PaymentDialog({
  invoice,
  onClose,
}: {
  invoice: Invoice;
  onClose: () => void;
}) {
  const save = useAddPayment(invoice.id);
  const [values, setValue] = useFormState({
    paid_on: today(),
    method: "bank_transfer" as PaymentMethod,
    amount: invoice.open as number | null,
    withheld: null as number | null,
    reference: "",
    note: "",
  });
  const error = save.error ? ApiError.from(save.error) : null;

  function submit() {
    save.mutate(
      {
        ...values,
        amount: values.amount ?? 0,
        withheld: values.withheld ?? 0,
      },
      { onSuccess: onClose },
    );
  }

  return (
    <FormDialog
      title={`Payment for ${invoice.number}`}
      submitLabel="Record payment"
      isBusy={save.isPending}
      error={error}
      onSubmit={submit}
      onClose={onClose}
    >
      <p>Left to pay: {formatMoney(invoice.open, invoice.currency)}</p>
      <MoneyField
        label="Amount received"
        required
        error={error?.fields.amount}
        value={values.amount}
        onChange={(amount) => setValue("amount", amount)}
      />
      <MoneyField
        label="Income tax held back (TDS)"
        hint="What the customer pays to the tax office for us. It counts as paid."
        error={error?.fields.withheld}
        value={values.withheld}
        onChange={(amount) => setValue("withheld", amount)}
      />
      <TextField
        label="Date"
        type="date"
        required
        error={error?.fields.paid_on}
        value={values.paid_on}
        onChange={(day) => setValue("paid_on", day)}
      />
      <SelectField
        label="Paid by"
        options={Object.entries(PAYMENT_METHODS).map(([value, label]) => ({
          value,
          label,
        }))}
        value={values.method}
        onChange={(method) => setValue("method", method as PaymentMethod)}
      />
      <TextField
        label="Reference"
        hint="Transaction or cheque number."
        error={error?.fields.reference}
        value={values.reference}
        onChange={(text) => setValue("reference", text)}
      />
      <TextField
        label="Internal note"
        error={error?.fields.note}
        value={values.note}
        onChange={(text) => setValue("note", text)}
      />
    </FormDialog>
  );
}
