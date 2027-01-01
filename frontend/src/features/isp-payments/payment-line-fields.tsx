"use client";

import { useState } from "react";

import { MoneyField } from "@/components/ui/money-field";
import { TextField } from "@/components/ui/text-field";

import type { LineValues } from "./payment-form";

interface PaymentLineFieldsProps {
  line: LineValues;
  /** The problem with a field, by the name that the API uses. */
  errorOf: (name: string) => string | undefined;
  onChange: (changes: Partial<LineValues>) => void;
}

/** One thing that is paid. Days and amounts follow the ISP's invoice. */
export function PaymentLineFields({
  line,
  errorOf,
  onChange,
}: PaymentLineFieldsProps) {
  // What is paid once has a single day, and no period to correct.
  const [hasPeriod] = useState(line.periodStart !== line.periodEnd);
  return (
    <fieldset className="border-line rounded-control grid grid-cols-2 gap-3 border p-3">
      <legend className="px-1 font-semibold">{line.label}</legend>
      {hasPeriod && (
        <>
          <TextField
            label="From"
            type="date"
            required
            error={errorOf("period_start")}
            value={line.periodStart}
            onChange={(periodStart) => onChange({ periodStart })}
          />
          <TextField
            label="Until"
            type="date"
            required
            error={errorOf("period_end")}
            value={line.periodEnd}
            onChange={(periodEnd) => onChange({ periodEnd })}
          />
        </>
      )}
      <MoneyField
        label="Before tax"
        required
        error={errorOf("net")}
        value={line.net}
        onChange={(net) => onChange({ net })}
      />
      <MoneyField
        label="Tax"
        error={errorOf("tax")}
        value={line.tax}
        onChange={(tax) => onChange({ tax })}
      />
    </fieldset>
  );
}
