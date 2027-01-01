"use client";

import { SelectField } from "@/components/ui/select-field";
import { TextAreaField } from "@/components/ui/text-area-field";
import { TextField } from "@/components/ui/text-field";
import type { TicketEntryInput } from "@/lib/api/generated";
import { toNumber } from "@/lib/format/to-number";

import { useTicketOptions } from "./use-ticket-options";

interface EntryFieldsProps {
  value: TicketEntryInput;
  /** Offers to write to the customer as well. */
  canReply?: boolean;
  /** Messages by field. */
  errors: Record<string, string>;
  onChange: (entry: TicketEntryInput) => void;
}

const READERS = [
  { value: "staff", label: "Staff only" },
  { value: "customer", label: "The customer and staff" },
];

/** Who reads it, kind, text and duration of a timeline entry. */
export function EntryFields({
  value,
  canReply = false,
  errors,
  onChange,
}: EntryFieldsProps) {
  const types = useTicketOptions().data?.entry_types ?? [];
  const type = types.find((item) => item.id === value.type_id);
  return (
    <>
      <div className="grid gap-4 sm:grid-cols-2">
        {canReply && (
          <SelectField
            label="Who can read it"
            options={READERS}
            value={value.is_public ? "customer" : "staff"}
            onChange={(reader) =>
              onChange({ ...value, is_public: reader === "customer" })
            }
          />
        )}
        <SelectField
          label="Kind"
          emptyLabel={value.is_public ? "Reply" : "Note"}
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
        hint={
          value.is_public
            ? "The customer can read this. They do not see your name."
            : "Only staff can read this."
        }
        required
        error={errors.body}
        value={value.body}
        onChange={(body) => onChange({ ...value, body })}
      />
    </>
  );
}
