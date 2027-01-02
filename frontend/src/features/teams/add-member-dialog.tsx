"use client";

import { RefreshCw } from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { FormDialog } from "@/components/ui/form-dialog";
import { SelectField } from "@/components/ui/select-field";
import { UserSearch } from "@/features/users/user-search";
import type { Team, TeamPosition } from "@/lib/api/generated";

import { POSITION_OPTIONS } from "./positions";
import { useSetTeamMember } from "./use-set-team-member";

interface AddMemberDialogProps {
  team: Team;
  /** People who are in the team already, and are not offered. */
  memberIds: string[];
  onClose: () => void;
}

/** Chooses a person and what they will be in the team. */
export function AddMemberDialog({
  team,
  memberIds,
  onClose,
}: AddMemberDialogProps) {
  const setMember = useSetTeamMember(team.id);
  const [person, setPerson] = useState<{ id: string; name: string } | null>(
    null,
  );
  const [position, setPosition] = useState<TeamPosition>("employee");
  const role =
    position === "lead" ? team.lead_role_name : team.employee_role_name;

  return (
    <FormDialog
      title={`Add to ${team.name}`}
      submitLabel="Add to team"
      isBusy={setMember.isPending}
      isIncomplete={!person}
      error={setMember.error}
      onSubmit={() =>
        person &&
        setMember.mutate(
          { userId: person.id, position },
          { onSuccess: onClose },
        )
      }
      onClose={onClose}
    >
      {person ? (
        <div className="flex items-center justify-between gap-3">
          <span className="font-semibold">{person.name}</span>
          <Button icon={RefreshCw} look="quiet" onClick={() => setPerson(null)}>
            Choose someone else
          </Button>
        </div>
      ) : (
        <UserSearch excludedIds={memberIds} onPick={setPerson} />
      )}
      <SelectField
        label="Position"
        hint={role ? `Gives the role ${role}.` : "Gives no role."}
        options={POSITION_OPTIONS}
        value={position}
        onChange={(value) => setPosition(value as TeamPosition)}
      />
    </FormDialog>
  );
}
