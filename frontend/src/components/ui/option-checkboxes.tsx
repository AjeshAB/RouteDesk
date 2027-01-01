"use client";

import { Checkbox } from "./checkbox";

/** Something that can be ticked. */
export interface CheckboxOption {
  id: string;
  name: string;
}

interface OptionCheckboxesProps {
  legend: string;
  options: CheckboxOption[];
  /** Ids of the ticked ones. */
  value: string[];
  onChange: (ids: string[]) => void;
}

/** A tick box for each option of a list. */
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
