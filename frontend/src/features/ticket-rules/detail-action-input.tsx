"use client";

import { Select } from "@/components/ui/select";
import { DetailInput } from "@/features/fields/detail-input";
import { useRecordFields } from "@/features/fields/use-record-fields";
import type { Details } from "@/lib/api/generated";

interface DetailActionInputProps {
  /** The detail that a rule fills in, with its value. */
  value: Details;
  onChange: (details: Details) => void;
}

/** One optional detail of a ticket, and what a rule writes in it. */
export function DetailActionInput({ value, onChange }: DetailActionInputProps) {
  const fields = useRecordFields("ticket").flatMap((group) => group.fields);
  const key = Object.keys(value)[0] ?? "";
  const field = fields.find((item) => item.key === key);
  return (
    <div className="flex flex-col gap-2">
      <Select
        aria-label="Detail"
        required
        value={key}
        onChange={(event) =>
          onChange(event.target.value ? { [event.target.value]: null } : {})
        }
      >
        <option value="">Choose a detail</option>
        {fields.map((item) => (
          <option key={item.key} value={item.key}>
            {item.label}
          </option>
        ))}
      </Select>
      {field && (
        <DetailInput
          field={field}
          value={value[key] ?? undefined}
          onChange={(next) => onChange({ [key]: next } as Details)}
        />
      )}
    </div>
  );
}
