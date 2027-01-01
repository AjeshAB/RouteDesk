"use client";

import { Checkbox } from "@/components/ui/checkbox";
import { SelectField } from "@/components/ui/select-field";
import type { TeamSharing, TicketSharing } from "@/lib/api/generated";

import { SHARING } from "./sharing-options";

interface SharingFieldsProps {
  value: Required<TeamSharing>;
  onChange: (part: Partial<TeamSharing>) => void;
}

/** How the new tickets of a team find somebody. */
export function SharingFields({ value, onChange }: SharingFieldsProps) {
  return (
    <div>
      <SelectField
        label="New tickets are shared out"
        hint={SHARING[value.sharing].hint}
        options={Object.entries(SHARING).map(([key, { label }]) => ({
          value: key,
          label,
        }))}
        value={value.sharing}
        onChange={(sharing) => onChange({ sharing: sharing as TicketSharing })}
      />
      {value.sharing !== "by_hand" && (
        <div className="mt-2">
          <Checkbox
            label="Leads get tickets too"
            isChecked={value.shares_with_leads}
            onChange={(isOn) => onChange({ shares_with_leads: isOn })}
          />
          <Checkbox
            label="Leave out people who are away"
            isChecked={value.skips_away}
            onChange={(isOn) => onChange({ skips_away: isOn })}
          />
        </div>
      )}
    </div>
  );
}
