"use client";

import { Field } from "@/components/ui/field";
import { Select } from "@/components/ui/select";
import type { Team, TeamPlace, TeamPosition } from "@/lib/api/generated";

import { POSITION_OPTIONS } from "./positions";
import { withPlace } from "./team-places";

interface TeamPickerProps {
  teams: Team[];
  value: TeamPlace[];
  isDisabled?: boolean;
  onChange: (value: TeamPlace[]) => void;
}

/** Says which access comes with the chosen position. */
function hintFor(team: Team, position: TeamPosition | undefined) {
  if (!position) return team.description || undefined;
  const role =
    position === "lead" ? team.lead_role_name : team.employee_role_name;
  return role ? `Gives the role ${role}.` : "Gives no role.";
}

/** Chooses the teams of a person, and what they are in each. */
export function TeamPicker({
  teams,
  value,
  isDisabled = false,
  onChange,
}: TeamPickerProps) {
  const offered = teams.filter((team) => team.is_active);
  if (offered.length === 0) {
    return <p className="text-ink-muted">There are no teams in use yet.</p>;
  }
  return (
    <div className="grid gap-4 md:grid-cols-2">
      {offered.map((team) => {
        const position = value.find(
          (place) => place.team_id === team.id,
        )?.position;
        return (
          <Field key={team.id} label={team.name} hint={hintFor(team, position)}>
            {(control) => (
              <Select
                {...control}
                disabled={isDisabled}
                value={position ?? ""}
                onChange={(event) =>
                  onChange(
                    withPlace(
                      value,
                      team.id,
                      event.target.value as TeamPosition | "",
                    ),
                  )
                }
              >
                <option value="">Not in this team</option>
                {POSITION_OPTIONS.map((option) => (
                  <option key={option.value} value={option.value}>
                    {option.label}
                  </option>
                ))}
              </Select>
            )}
          </Field>
        );
      })}
    </div>
  );
}
