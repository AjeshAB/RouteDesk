"use client";

import { SelectField } from "@/components/ui/select-field";
import { TextField } from "@/components/ui/text-field";
import { useCurrentUser } from "@/features/auth/current-user-provider";
import { ListOptionSelect } from "@/features/lists/list-option-select";
import type { FileAudience, FileInput } from "@/lib/api/generated";

import { AUDIENCES } from "./audiences";

type About = Omit<FileInput, "name">;

/** What can be said about one file, or about several at once. */
export function AboutFileFields({
  value,
  errors = {},
  isStaffOnly = false,
  onChange,
}: {
  value: About;
  errors?: Record<string, string>;
  /** Nobody else can see files of this record, so there is nothing to choose. */
  isStaffOnly?: boolean;
  onChange: <Name extends keyof About>(name: Name, value: About[Name]) => void;
}) {
  // What customers add is always for both sides, and staff sort it.
  const isStaff = useCurrentUser().portal === "operations";
  return (
    <>
      {isStaff && (
        <>
          <ListOptionSelect
            list="file_type"
            label="Type"
            error={errors.type_id}
            value={value.type_id}
            onChange={(id) => onChange("type_id", id)}
          />
          {!isStaffOnly && (
            <SelectField
              label="Who can see it"
              hint="Keep ISP invoices to staff who see costs."
              error={errors.audience}
              options={AUDIENCES}
              value={value.audience}
              onChange={(audience) =>
                onChange("audience", audience as FileAudience)
              }
            />
          )}
        </>
      )}
      <TextField
        label="Note"
        hint="Everyone who can see the file can read this."
        error={errors.note}
        value={value.note}
        onChange={(note) => onChange("note", note)}
      />
    </>
  );
}
