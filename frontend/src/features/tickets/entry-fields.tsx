"use client";

import { SelectField } from "@/components/ui/select-field";
import { TextAreaField } from "@/components/ui/text-area-field";
import { TextField } from "@/components/ui/text-field";
import type { TicketEntryInput } from "@/lib/api/generated";
import { toNumber } from "@/lib/format/to-number";

import { useTicketOptions } from "./use-ticket-options";

interface EntryFieldsProps {
  value: TicketEntryInput;
  /** Messages by field. */
  errors: Record<string, string>;
  onChange: (entry: TicketEntryInput) => void;
}

/** Kind, text and duration of a timeline entry. */
export function EntryFields({ value, errors, onChange }: EntryFieldsProps) {
  const types = useTicketOptions().data?.entry_types ?? [];
  const type = types.find((item) => item.id === value.type_id);
  return (
    <>
      <div className="grid gap-4 sm:grid-cols-2">
        <SelectField
          label="Kind"
          emptyLabel="Note"
          error={errors.type_id}
          options={types
            .filter((item) => item.is_active || item.id === value.type_id)
            .map((item) => ({ value: item.id, label: item.name }))}
          value={value.type_id}
          onChange={(id) => onChange({ ...value, type_id: id || null })}
        />
        {type?.has_duration && (
          <TextField
            label="Minutes"
            type="number"
            min={1}
            error={errors.duration_minutes}
            value={value.duration_minutes}
            onChange={(text) =>
              onChange({ ...value, duration_minutes: toNumber(text) })
            }
          />
        )}
      </div>
      <TextAreaField
        label="Text"
        hint="Only staff can see this."
        required
        error={errors.body}
        value={value.body}
        onChange={(body) => onChange({ ...value, body })}
      />
    </>
  );
}
