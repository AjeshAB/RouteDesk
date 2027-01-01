"use client";

import { ListField } from "@/components/ui/list-field";
import { TextField } from "@/components/ui/text-field";
import type { AlertCondition, AlertConditions } from "@/lib/api/generated";
import { toNumber } from "@/lib/format/to-number";

import { CONDITIONS } from "./condition-names";

interface ConditionInputsProps {
  /** The conditions that the event has. */
  conditions: AlertCondition[];
  value: AlertConditions;
  errors?: Record<string, string>;
  onChange: (value: AlertConditions) => void;
}

/** How bad or how near something has to be. */
export function ConditionInputs({
  conditions,
  value,
  errors = {},
  onChange,
}: ConditionInputsProps) {
  return conditions.map((condition) => {
    const shared = { ...CONDITIONS[condition], error: errors[condition] };
    if (condition === "days_before" || condition === "days_after") {
      return (
        <ListField
          key={condition}
          {...shared}
          value={(value[condition] ?? []).map(String)}
          onChange={(list) =>
            onChange({
              ...value,
              // Whole numbers only. Anything else is left out.
              [condition]: list
                .filter((entry) => /^\d{1,3}$/.test(entry))
                .map(Number),
            })
          }
        />
      );
    }
    return (
      <TextField
        key={condition}
        {...shared}
        type="number"
        min={0}
        value={value[condition]}
        onChange={(text) => onChange({ ...value, [condition]: toNumber(text) })}
      />
    );
  });
}
