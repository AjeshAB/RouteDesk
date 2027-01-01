"use client";

import { useState } from "react";

import { Checkbox } from "@/components/ui/checkbox";
import { FormDialog } from "@/components/ui/form-dialog";
import { MoneyField } from "@/components/ui/money-field";
import { TextField } from "@/components/ui/text-field";
import { ApiError } from "@/lib/api/api-error";
import type { InvoiceDetails } from "@/lib/api/generated";
import { formatMoney } from "@/lib/format/money";
import { formatPeriod } from "@/lib/format/period";

import { useCreditInvoice } from "./use-credit-invoice";

interface CreditDialogProps {
  invoice: InvoiceDetails;
  onClose: () => void;
  /** Receives the id of the credit note. */
  onCreated: (id: string) => void;
}

/** Takes back an invoice, or a part of it. */
export function CreditDialog({
  invoice,
  onClose,
  onCreated,
}: CreditDialogProps) {
  const save = useCreditInvoice(invoice.id);
  const lines = invoice.lines.filter((line) => line.net > line.credited);
  const [reason, setReason] = useState("");
  const [billAgain, setBillAgain] = useState(false);
  const [amounts, setAmounts] = useState<Record<string, number | null>>(() =>
    Object.fromEntries(
      lines.map((line) => [line.id, line.net - line.credited]),
    ),
  );
  const error = save.error ? ApiError.from(save.error) : null;

  function submit() {
    save.mutate(
      {
        reason,
        bill_again: billAgain,
        lines: lines.map((line) => ({
          line_id: line.id,
          net: amounts[line.id] ?? 0,
        })),
      },
      { onSuccess: (note) => onCreated(note.id) },
    );
  }

  return (
    <FormDialog
      title={`Credit note for ${invoice.number}`}
      submitLabel="Issue credit note"
      isBusy={save.isPending}
      error={error}
      onSubmit={submit}
      onClose={onClose}
    >
      <TextField
        label="Reason"
        hint="Printed on the credit note."
        required
        error={error?.fields.reason}
        value={reason}
        onChange={setReason}
      />
      <p>
        Enter what to take back from each line, before tax. The tax follows by
        itself. Empty a line to leave it as it is.
      </p>
      {lines.map((line) => (
        <MoneyField
          key={line.id}
          label={`${line.description}, ${line.place}`}
          hint={`${formatPeriod(line.period_start, line.period_end)}, up to ${formatMoney(line.net - line.credited, invoice.currency)}`}
          value={amounts[line.id]}
          onChange={(amount) => setAmounts({ ...amounts, [line.id]: amount })}
        />
      ))}
      {error?.fields.lines && (
        <p className="text-bad text-sm">{error.fields.lines}</p>
      )}
      <Checkbox
        label="Invoice these periods again"
        description="For corrections. Change the price first. A new invoice is then made for lines that you take back completely."
        isChecked={billAgain}
        onChange={setBillAgain}
      />
      {error?.fields.bill_again && (
        <p className="text-bad text-sm">{error.fields.bill_again}</p>
      )}
    </FormDialog>
  );
}
