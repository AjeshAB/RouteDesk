"use client";

import { SelectField } from "@/components/ui/select-field";
import { TextField } from "@/components/ui/text-field";
import type { TicketSettingsInput, TicketType } from "@/lib/api/generated";
import { toNumber } from "@/lib/format/to-number";

interface PaymentTicketFieldsProps {
  types: TicketType[];
  value: Pick<TicketSettingsInput, "payment_type_id" | "payment_days">;
  /** Messages by field. */
  errors?: Record<string, string>;
  onTypeChange: (id: string | null) => void;
  onDaysChange: (days: number) => void;
}

/** Whether a payment to an ISP that falls due gets a ticket, and when. */
export function PaymentTicketFields({
  types,
  value,
  errors = {},
  onTypeChange,
  onDaysChange,
}: PaymentTicketFieldsProps) {
  return (
    <div className="grid gap-4 md:grid-cols-3">
      <SelectField
        label="Type of the ticket for an ISP payment"
        hint="Each link gets one ticket for what is due. It closes by itself once the payments are recorded, and never shows amounts."
        emptyLabel="Payments get no tickets"
        error={errors.payment_type_id}
        options={types
          .filter((type) => type.is_active || type.id === value.payment_type_id)
          .map((type) => ({ value: type.id, label: type.name }))}
        value={value.payment_type_id}
        onChange={(id) => onTypeChange(id || null)}
      />
      {value.payment_type_id && (
        <TextField
          label="Days before the payment is due"
          hint="When the ticket is raised."
          type="number"
          min={0}
          max={60}
          required
          error={errors.payment_days}
          value={value.payment_days}
          onChange={(text) => onDaysChange(toNumber(text) ?? 0)}
        />
      )}
    </div>
  );
}
