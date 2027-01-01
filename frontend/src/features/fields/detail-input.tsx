"use client";

import { SelectField } from "@/components/ui/select-field";
import { TextAreaField } from "@/components/ui/text-area-field";
import { TextField } from "@/components/ui/text-field";
import type { RecordField } from "@/lib/api/generated";
import { toNumber } from "@/lib/format/to-number";

import { describeRequirement } from "./requirement";

interface DetailInputProps {
  field: RecordField;
  value: unknown;
  error?: string;
  onChange: (value: unknown) => void;
}

const YES_NO = [
  { value: "yes", label: "Yes" },
  { value: "no", label: "No" },
];

/** Says whether the detail is needed, and who sees it. */
function hintFor({ rule, is_internal }: RecordField): string | undefined {
  const hints = [
    rule.required_from && `${describeRequirement(rule.required_from)}.`,
    is_internal && "Only staff can see this.",
  ];
  return hints.filter(Boolean).join(" ") || undefined;
}

/** The input that fits the type of a detail. */
export function DetailInput({
  field,
  value,
  error,
  onChange,
}: DetailInputProps) {
  const shared = {
    label: field.unit ? `${field.label} (${field.unit})` : field.label,
    hint: hintFor(field),
    error,
  };
  switch (field.type) {
    case "long_text":
      return (
        <TextAreaField
          {...shared}
          value={value as string | undefined}
          onChange={onChange}
        />
      );
    case "choice":
      return (
        <SelectField
          {...shared}
          emptyLabel="Not filled in"
          options={field.options.map((option) => ({
            value: option,
            label: option,
          }))}
          value={value as string | undefined}
          onChange={onChange}
        />
      );
    case "yes_no":
      return (
        <SelectField
          {...shared}
          emptyLabel="Not filled in"
          options={YES_NO}
          value={value === undefined ? "" : value ? "yes" : "no"}
          onChange={(answer) => onChange(answer && answer === "yes")}
        />
      );
    case "number":
      return (
        <TextField
          {...shared}
          type="number"
          step="any"
          value={value as number | undefined}
          onChange={(text) => onChange(toNumber(text))}
        />
      );
    default:
      return (
        <TextField
          {...shared}
          type={field.type === "date" ? "date" : "text"}
          value={value as string | undefined}
          onChange={onChange}
        />
      );
  }
}
