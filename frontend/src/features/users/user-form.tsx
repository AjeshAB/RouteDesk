"use client";

import { useState, type FormEvent } from "react";

import { Alert } from "@/components/ui/alert";
import { Button, ButtonLink } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Field } from "@/components/ui/field";
import { Panel } from "@/components/ui/panel";
import { Select } from "@/components/ui/select";
import { TextInput } from "@/components/ui/text-input";
import { applyRoleSet } from "@/features/role-sets/apply-role-set";
import { useCan } from "@/features/auth/current-user-provider";
import { ProjectPicker } from "@/features/projects/project-picker";
import { TeamPicker } from "@/features/teams/team-picker";
import { RolePicker } from "@/features/roles/role-picker";
import { ApiError } from "@/lib/api/api-error";
import type {
  RoleResponse,
  RoleSet,
  Team,
  TeamPlace,
  User,
  UserRequest,
} from "@/lib/api/generated";

interface UserFormProps {
  roles: RoleResponse[];
  roleSets: RoleSet[];
  teams: Team[];
  /** The user to change. Leave out to add one. */
  user?: User;
  isReadOnly?: boolean;
  /** People cannot change their own access or deactivate themselves. */
  isOwnAccount?: boolean;
  isBusy: boolean;
  error: unknown;
  onSubmit: (details: UserRequest) => void;
}

/** Name, email, status, teams, roles and projects of a user. */
export function UserForm({
  roles,
  roleSets,
  teams,
  user,
  isReadOnly = false,
  isOwnAccount = false,
  isBusy,
  error: rawError,
  onSubmit,
}: UserFormProps) {
  const [fullName, setFullName] = useState(user?.full_name ?? "");
  const [email, setEmail] = useState(user?.email ?? "");
  const [isActive, setIsActive] = useState(user?.is_active ?? true);
  const [roleIds, setRoleIds] = useState(
    user?.roles.map((role) => role.id) ?? [],
  );
  const [places, setPlaces] = useState<TeamPlace[]>(
    user?.teams.map((team) => ({
      team_id: team.id,
      position: team.position,
    })) ?? [],
  );
  const [projects, setProjects] = useState(user?.projects ?? []);
  const canSeeProjects = useCan("projects.view");
  // Staff see every project, so only customers are limited to some.
  const isCustomer = roles.some(
    (role) => role.portal === "customer" && roleIds.includes(role.id),
  );
  const isAccessLocked = isReadOnly || isOwnAccount;
  const error = rawError ? ApiError.from(rawError) : null;

  function applySet(id: string) {
    const set = roleSets.find((item) => item.id === id);
    if (!set) return;
    const current = roles.filter((role) => roleIds.includes(role.id));
    setRoleIds(applyRoleSet(current, set));
  }

  function submit(event: FormEvent) {
    event.preventDefault();
    onSubmit({
      full_name: fullName,
      email,
      is_active: isActive,
      role_ids: roleIds,
      // Teams are for staff.
      teams: isCustomer ? [] : places,
      project_ids: isCustomer ? projects.map((project) => project.id) : [],
    });
  }

  return (
    <form onSubmit={submit} className="flex flex-col gap-4">
      <Panel title="Details">
        <div className="grid gap-4 md:grid-cols-2">
          <Field label="Full name" error={error?.fields.full_name}>
            {(control) => (
              <TextInput
                {...control}
                required
                maxLength={120}
                autoComplete="off"
                disabled={isReadOnly}
                value={fullName}
                onChange={(event) => setFullName(event.target.value)}
              />
            )}
          </Field>
          <Field
            label="Email"
            hint="Used to log in."
            error={error?.fields.email}
          >
            {(control) => (
              <TextInput
                {...control}
                type="email"
                required
                autoComplete="off"
                disabled={isReadOnly}
                value={email}
                onChange={(event) => setEmail(event.target.value)}
              />
            )}
          </Field>
        </div>
        {user && (
          <Checkbox
            label="Active"
            description="Unticking logs the user out everywhere and stops them logging in."
            isChecked={isActive}
            isDisabled={isAccessLocked}
            onChange={setIsActive}
          />
        )}
      </Panel>

      {isOwnAccount && !isReadOnly && (
        <Alert tone="warn">
          You cannot change your own teams and roles here. Ask another
          administrator.
        </Alert>
      )}

      {!isCustomer && (
        <Panel
          title="Teams"
          description="Each team gives the access that its Leads or Employees need."
        >
          <TeamPicker
            teams={teams}
            value={places}
            isDisabled={isAccessLocked}
            onChange={setPlaces}
          />
          {error?.fields.teams && (
            <p className="text-bad text-sm">{error.fields.teams}</p>
          )}
        </Panel>
      )}

      <Panel
        title="Roles"
        description="Access that does not depend on a team. Staff in a team often need none."
      >
        {!isAccessLocked && roleSets.length > 0 && (
          <div className="max-w-sm">
            <Field label="Apply a role set" hint="Ticks all roles in the set.">
              {(control) => (
                <Select
                  {...control}
                  // Always back to the prompt: this is an action, not a value.
                  value=""
                  onChange={(event) => applySet(event.target.value)}
                >
                  <option value="">Choose a role set</option>
                  {roleSets.map((set) => (
                    <option key={set.id} value={set.id}>
                      {set.name}
                    </option>
                  ))}
                </Select>
              )}
            </Field>
          </div>
        )}
        <RolePicker
          roles={roles}
          selectedIds={roleIds}
          isDisabled={isAccessLocked}
          onChange={setRoleIds}
        />
        {error?.fields.role_ids && (
          <p className="text-bad text-sm">{error.fields.role_ids}</p>
        )}
      </Panel>

      {isCustomer && (
        <Panel
          title="Projects"
          description="This customer sees only what belongs to these projects."
        >
          <ProjectPicker
            selected={projects}
            isDisabled={isAccessLocked || !canSeeProjects}
            onChange={setProjects}
          />
          {error?.fields.project_ids && (
            <p className="text-bad text-sm">{error.fields.project_ids}</p>
          )}
        </Panel>
      )}

      <ErrorAlert error={error} />
      <div className="flex justify-end gap-2">
        <ButtonLink href="/operations/users">
          {isReadOnly ? "Back to users" : "Cancel"}
        </ButtonLink>
        {!isReadOnly && (
          <Button type="submit" look="primary" isBusy={isBusy}>
            {user ? "Save changes" : "Add user"}
          </Button>
        )}
      </div>
    </form>
  );
}
