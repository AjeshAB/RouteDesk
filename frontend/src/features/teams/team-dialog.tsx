"use client";

import { useState } from "react";

import { Checkbox } from "@/components/ui/checkbox";
import { ErrorAlert } from "@/components/ui/error-alert";
import { FormDialog } from "@/components/ui/form-dialog";
import { SelectField } from "@/components/ui/select-field";
import { TextField } from "@/components/ui/text-field";
import { useRoles } from "@/features/roles/use-roles";
import { ApiError } from "@/lib/api/api-error";
import type { Team, TeamInput, TeamSharing } from "@/lib/api/generated";

import { SharingFields } from "./sharing-fields";
import { useSaveTeam } from "./use-save-team";

interface TeamDialogProps {
  /** The team to change. Leave out to add one. */
  team?: Team;
  onClose: () => void;
}

/** Name of a team, the roles that it gives, and how it shares out tickets. */
export function TeamDialog({ team, onClose }: TeamDialogProps) {
  const roles = useRoles();
  const save = useSaveTeam(team?.id);
  const [input, setInput] = useState<TeamInput & Required<TeamSharing>>({
    name: team?.name ?? "",
    description: team?.description ?? "",
    lead_role_id: team?.lead_role_id ?? null,
    employee_role_id: team?.employee_role_id ?? null,
    is_active: team?.is_active ?? true,
    sharing: team?.sharing ?? "by_hand",
    shares_with_leads: team?.shares_with_leads ?? false,
    skips_away: team?.skips_away ?? true,
  });
  const change = (part: Partial<TeamInput>) => setInput({ ...input, ...part });
  const fields = save.error ? ApiError.from(save.error).fields : {};
  // Admin is given to one person at a time, and customers are not in teams.
  const options = (roles.data ?? [])
    .filter((role) => role.portal === "operations" && !role.is_protected)
    .map((role) => ({ value: role.id, label: role.name }));

  return (
    <FormDialog
      title={team ? `Edit ${team.name}` : "New team"}
      submitLabel={team ? "Save changes" : "Add team"}
      isBusy={save.isPending}
      isIncomplete={!roles.data}
      error={save.error}
      onSubmit={() => save.mutate(input, { onSuccess: onClose })}
      onClose={onClose}
    >
      <ErrorAlert error={roles.error} />
      <TextField
        label="Name"
        required
        maxLength={60}
        value={input.name}
        error={fields.name}
        onChange={(name) => change({ name })}
      />
      <TextField
        label="What the team works on"
        maxLength={200}
        value={input.description}
        error={fields.description}
        onChange={(description) => change({ description })}
      />
      <SelectField
        label="Role for Leads"
        hint="Every Lead of this team has it while they are in the team."
        options={options}
        emptyLabel="No role"
        value={input.lead_role_id}
        error={fields.lead_role_id}
        onChange={(id) => change({ lead_role_id: id || null })}
      />
      <SelectField
        label="Role for Employees"
        options={options}
        emptyLabel="No role"
        value={input.employee_role_id}
        error={fields.employee_role_id}
        onChange={(id) => change({ employee_role_id: id || null })}
      />
      <SharingFields value={input} onChange={change} />
      {team && (
        <Checkbox
          label="In use"
          description="Only a team without people can be switched off."
          isChecked={input.is_active}
          onChange={(is_active) => change({ is_active })}
        />
      )}
    </FormDialog>
  );
}
