"use client";

import { SelectField } from "@/components/ui/select-field";
import type { ListKey } from "@/lib/api/generated";

import { useListOptions } from "./use-list-options";

interface ListOptionSelectProps {
  list: ListKey;
  label: string;
  hint?: string;
  error?: string;
  required?: boolean;
  /** Id of the choice. */
  value: string | null | undefined;
  onChange: (id: string | null) => void;
}

/** A drop-down list with the choices of an editable list. */
export function ListOptionSelect({
  list,
  value,
  onChange,
  ...rest
}: ListOptionSelectProps) {
  const options = (useListOptions().data ?? []).filter(
    (option) =>
      option.list === list &&
      // A choice that was switched off stays where it was used.
      (option.is_active || option.id === value),
  );
  return (
    <SelectField
      {...rest}
      emptyLabel={rest.required ? "Choose one" : "Not filled in"}
      options={options.map((option) => ({
        value: option.id,
        label: option.label,
      }))}
      value={value}
      onChange={(id) => onChange(id || null)}
    />
  );
}
