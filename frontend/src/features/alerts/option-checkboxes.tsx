"use client";

import { Checkbox } from "@/components/ui/checkbox";
import type { RecipientOption } from "@/lib/api/generated";

interface OptionCheckboxesProps {
  legend: string;
  options: RecipientOption[];
  /** Ids of the ticked ones. */
  value: string[];
  onChange: (ids: string[]) => void;
}

/** A tick box for each role or person. */
export function OptionCheckboxes({
  legend,
  options,
  value,
  onChange,
}: OptionCheckboxesProps) {
  return (
    <fieldset>
      <legend className="font-medium">{legend}</legend>
      <div className="max-h-48 overflow-y-auto">
        {options.map((option) => (
          <Checkbox
            key={option.id}
            label={option.name}
            isChecked={value.includes(option.id)}
            onChange={(isChecked) =>
              onChange(
                isChecked
                  ? [...value, option.id]
                  : value.filter((id) => id !== option.id),
              )
            }
          />
        ))}
      </div>
    </fieldset>
  );
}
