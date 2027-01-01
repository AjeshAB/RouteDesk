"use client";

import { MoneyField } from "@/components/ui/money-field";
import { TextField } from "@/components/ui/text-field";
import { PaymentMethodSelect } from "@/features/payment-methods/payment-method-select";
import { formatMoney } from "@/lib/format/money";

import { amountToSend, type PaymentValues } from "./payment-form";
import { PaymentLineFields } from "./payment-line-fields";

interface PaymentFieldsProps {
  currency: string;
  values: PaymentValues;
  errors?: Record<string, string>;
  onChange: <Name extends keyof PaymentValues>(
    name: Name,
    value: PaymentValues[Name],
  ) => void;
}

/** What is entered about a payment to an ISP. */
export function PaymentFields({
  currency,
  values,
  errors = {},
  onChange,
}: PaymentFieldsProps) {
  return (
    <>
      {values.lines.map((line, index) => (
        <PaymentLineFields
          key={`${line.chargeId} ${index}`}
          line={line}
          errorOf={(name) => errors[`lines.${index}.${name}`]}
          onChange={(changes) =>
            onChange(
              "lines",
              values.lines.map((item) =>
                item === line ? { ...item, ...changes } : item,
              ),
            )
          }
        />
      ))}
      {errors.lines && <p className="text-bad text-sm">{errors.lines}</p>}
      <MoneyField
        label="Income tax held back (TDS)"
        hint="What you pay to the tax office instead of the ISP."
        error={errors.withheld}
        value={values.withheld}
        onChange={(amount) => onChange("withheld", amount)}
      />
      <p>
        Sent to the ISP:{" "}
        <strong className="font-semibold">
          {formatMoney(amountToSend(values), currency)}
        </strong>
      </p>
      <div className="grid gap-4 sm:grid-cols-2">
        <TextField
          label="Paid on"
          type="date"
          required
          error={errors.paid_on}
          value={values.paidOn}
          onChange={(day) => onChange("paidOn", day)}
        />
        <PaymentMethodSelect
          value={values.method}
          onChange={(method) => onChange("method", method)}
        />
        <TextField
          label="ISP's invoice number"
          error={errors.bill_number}
          value={values.billNumber}
          onChange={(text) => onChange("billNumber", text)}
        />
        <TextField
          label="Invoice date"
          type="date"
          error={errors.billed_on}
          value={values.billedOn}
          onChange={(day) => onChange("billedOn", day)}
        />
      </div>
      <TextField
        label="Reference"
        hint="Transaction or cheque number."
        error={errors.reference}
        value={values.reference}
        onChange={(text) => onChange("reference", text)}
      />
      <TextField
        label="Note"
        error={errors.note}
        value={values.note}
        onChange={(text) => onChange("note", text)}
      />
    </>
  );
}
