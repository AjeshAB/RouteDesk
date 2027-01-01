"use client";

import { Checkbox } from "@/components/ui/checkbox";
import { OptionCheckboxes } from "@/components/ui/option-checkboxes";
import type { StatusMove, TicketStatus } from "@/lib/api/generated";

import { everyMove, withTargets } from "./moves";

interface MovesFieldProps {
  /** The statuses that the type uses. */
  statuses: TicketStatus[];
  /** The allowed changes. Empty for all. */
  value: StatusMove[];
  onChange: (moves: StatusMove[]) => void;
}

/** Which status can follow which. */
export function MovesField({ statuses, value, onChange }: MovesFieldProps) {
  const ids = statuses.map((status) => status.id);
  return (
    <div>
      <Checkbox
        label="Allow every change of status"
        description="Untick to choose which status can follow which."
        isChecked={value.length === 0}
        onChange={(isEvery) => onChange(isEvery ? [] : everyMove(ids))}
      />
      {value.length > 0 && (
        <div className="mt-2 grid gap-4 sm:grid-cols-2">
          {statuses.map((status) => (
            <OptionCheckboxes
              key={status.id}
              legend={`${status.name} can change to`}
              options={statuses.filter((other) => other.id !== status.id)}
              value={value
                .filter((move) => move.from === status.id)
                .map((move) => move.to)}
              onChange={(targets) => {
                const moves = withTargets(value, status.id, targets);
                // Without any, every change would be allowed again.
                if (moves.length > 0) onChange(moves);
              }}
            />
          ))}
        </div>
      )}
    </div>
  );
}
