"use client";

import { Checkbox } from "@/components/ui/checkbox";
import { SelectField } from "@/components/ui/select-field";
import type { FieldRule, RecordKind, RequiredFrom } from "@/lib/api/generated";

import { describeRequirement, REQUIREMENTS } from "./requirement";

interface FieldRuleInputsProps {
  record: RecordKind;
  value: FieldRule;
  error?: string;
  onChange: (rule: FieldRule) => void;
}

/** Whether a field is shown, and from when it is required. */
export function FieldRuleInputs({
  record,
  value,
  error,
  onChange,
}: FieldRuleInputsProps) {
  // Only links pass through stages.
  const moments = record === "link" ? REQUIREMENTS : REQUIREMENTS.slice(0, 1);
  return (
    <>
      <Checkbox
        label="Show this field"
        description="Unticking hides it from forms and pages. What was filled in is kept."
        isChecked={value.is_shown}
        onChange={(isShown) =>
          onChange({
            is_shown: isShown,
            // Nobody can fill in what they cannot see.
            required_from: isShown ? value.required_from : null,
          })
        }
      />
      {value.is_shown && (
        <SelectField
          label="Required"
          hint={
            record === "link"
              ? "A link cannot move to a stage while a field that it requires is empty."
              : "A required field has to be filled in before the record can be saved."
          }
          error={error}
          emptyLabel="Optional"
          options={moments.map((from) => ({
            value: from,
            label: describeRequirement(from),
          }))}
          value={value.required_from}
          onChange={(from) =>
            onChange({
              ...value,
              required_from: (from || null) as RequiredFrom | null,
            })
          }
        />
      )}
    </>
  );
}
