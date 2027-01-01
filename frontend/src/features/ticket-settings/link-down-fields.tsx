"use client";

import { SelectField } from "@/components/ui/select-field";
import { TextField } from "@/components/ui/text-field";
import type { TicketSettingsInput, TicketType } from "@/lib/api/generated";
import { toNumber } from "@/lib/format/to-number";

interface LinkDownFieldsProps {
  types: TicketType[];
  value: Pick<TicketSettingsInput, "link_down_type_id" | "link_down_minutes">;
  /** Messages by field. */
  errors?: Record<string, string>;
  onTypeChange: (id: string | null) => void;
  onMinutesChange: (minutes: number) => void;
}

/** Whether monitoring raises a ticket for a link that is down, and when. */
export function LinkDownFields({
  types,
  value,
  errors = {},
  onTypeChange,
  onMinutesChange,
}: LinkDownFieldsProps) {
  return (
    <div className="grid gap-4 md:grid-cols-3">
      <SelectField
        label="Type of the ticket for a link that is down"
        hint="A link gets one ticket for each outage, and none while its alerts are paused."
        emptyLabel="Monitoring raises no tickets"
        error={errors.link_down_type_id}
        options={types
          .filter(
            (type) => type.is_active || type.id === value.link_down_type_id,
          )
          .map((type) => ({ value: type.id, label: type.name }))}
        value={value.link_down_type_id}
        onChange={(id) => onTypeChange(id || null)}
      />
      {value.link_down_type_id && (
        <TextField
          label="Minutes before the ticket"
          hint="How long the link has to be down."
          type="number"
          min={0}
          required
          error={errors.link_down_minutes}
          value={value.link_down_minutes}
          onChange={(text) => onMinutesChange(toNumber(text) ?? 0)}
        />
      )}
    </div>
  );
}
