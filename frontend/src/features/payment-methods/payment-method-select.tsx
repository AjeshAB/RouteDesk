"use client";

import { SelectField } from "@/components/ui/select-field";
import type { PaymentMethod } from "@/lib/api/generated";

import { PAYMENT_METHODS } from "./payment-methods";

/** Chooses how something was paid. */
export function PaymentMethodSelect({
  value,
  onChange,
}: {
  value: PaymentMethod;
  onChange: (method: PaymentMethod) => void;
}) {
  return (
    <SelectField
      label="Paid by"
      options={Object.entries(PAYMENT_METHODS).map(([value, label]) => ({
        value,
        label,
      }))}
      value={value}
      onChange={(method) => onChange(method as PaymentMethod)}
    />
  );
}
