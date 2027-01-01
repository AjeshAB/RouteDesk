"use client";

import { MultiSelect } from "@/components/ui/multi-select";
import { TextInput } from "@/components/ui/text-input";
import type { TicketCondition, TicketField } from "@/lib/api/generated";

import { operatorsFor } from "./operators";
import { useFieldChoices } from "./use-field-choices";

interface FilterValueProps {
  field: TicketField;
  condition: Required<TicketCondition>;
  /** Whether somebody looks at the result, who can be "me". */
  hasReader: boolean;
  onChange: (values: string[]) => void;
}

/** Choices that stand for whoever looks. */
const PERSONAL: Record<string, { value: string; label: string }[]> = {
  assignees: [{ value: "me", label: "Me" }],
  followers: [{ value: "me", label: "Me" }],
  team: [{ value: "mine", label: "My teams" }],
};

/** The inputs for what a filter compares with. */
export function FilterValue({
  field,
  condition,
  hasReader,
  onChange,
}: FilterValueProps) {
  const choicesOf = useFieldChoices();
  const { operator, values } = condition;
  const takes = operatorsFor(field.kind).find(
    (info) => info.operator === operator,
  )?.takes;
  if (!takes) return null;
  if (takes === "many") {
    return (
      <MultiSelect
        label={`Values for ${field.label}`}
        placeholder="Choose"
        options={[
          ...((hasReader && PERSONAL[field.key]) || []),
          ...choicesOf(field),
        ]}
        value={values}
        onChange={onChange}
      />
    );
  }
  const isDays = operator === "last_days" || operator === "next_days";
  const type =
    field.kind === "number" || isDays
      ? "number"
      : field.kind === "date"
        ? "date"
        : "text";
  const input = (index: number, label: string) => (
    <TextInput
      type={type}
      aria-label={label}
      placeholder={isDays ? "Number of days" : undefined}
      min={isDays ? 1 : undefined}
      step={isDays ? 1 : "any"}
      // "today" can be in a ready-made view, and a date input cannot show it.
      value={values[index] === "today" ? "" : (values[index] ?? "")}
      onChange={(event) => {
        const next = Array.from({ length: takes }, (_, at) => values[at] ?? "");
        next[index] = event.target.value;
        onChange(next);
      }}
    />
  );
  return takes === 2 ? (
    <div className="flex items-center gap-2">
      {input(0, `${field.label} from`)}
      <span className="text-ink-muted">and</span>
      {input(1, `${field.label} to`)}
    </div>
  ) : (
    input(0, `Value for ${field.label}`)
  );
}
