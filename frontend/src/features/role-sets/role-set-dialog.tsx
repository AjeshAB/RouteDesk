"use client";

import { Plus, Save, X } from "lucide-react";
import { useState, type FormEvent } from "react";

import { Button } from "@/components/ui/button";
import { Dialog } from "@/components/ui/dialog";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Field } from "@/components/ui/field";
import { TextInput } from "@/components/ui/text-input";
import { RolePicker } from "@/features/roles/role-picker";
import { ApiError } from "@/lib/api/api-error";
import type { RoleResponse, RoleSet } from "@/lib/api/generated";

import { useSaveRoleSet } from "./use-save-role-set";

interface RoleSetDialogProps {
  roles: RoleResponse[];
  /** The set to change. Leave out to create one. */
  roleSet?: RoleSet;
  onClose: () => void;
}

/** Name and roles of a role set. */
export function RoleSetDialog({ roles, roleSet, onClose }: RoleSetDialogProps) {
  const save = useSaveRoleSet(roleSet?.id);
  const [name, setName] = useState(roleSet?.name ?? "");
  const [description, setDescription] = useState(roleSet?.description ?? "");
  const [roleIds, setRoleIds] = useState(
    roleSet?.roles.map((role) => role.id) ?? [],
  );

  function submit(event: FormEvent) {
    event.preventDefault();
    save.mutate(
      { name, description, role_ids: roleIds },
      { onSuccess: onClose },
    );
  }

  const error = save.error ? ApiError.from(save.error) : null;
  return (
    <Dialog
      title={roleSet ? `Edit ${roleSet.name}` : "New role set"}
      onClose={onClose}
    >
      <form onSubmit={submit} className="flex flex-col gap-4">
        <Field label="Name" error={error?.fields.name}>
          {(control) => (
            <TextInput
              {...control}
              required
              maxLength={60}
              value={name}
              onChange={(event) => setName(event.target.value)}
            />
          )}
        </Field>
        <Field label="Description" error={error?.fields.description}>
          {(control) => (
            <TextInput
              {...control}
              maxLength={200}
              value={description}
              onChange={(event) => setDescription(event.target.value)}
            />
          )}
        </Field>
        <RolePicker roles={roles} selectedIds={roleIds} onChange={setRoleIds} />
        {error?.fields.role_ids && (
          <p className="text-bad text-sm">{error.fields.role_ids}</p>
        )}
        <ErrorAlert error={error} />
        <div className="flex justify-end gap-2">
          <Button icon={X} onClick={onClose}>
            Cancel
          </Button>
          <Button
            type="submit"
            look="primary"
            icon={roleSet ? Save : Plus}
            isBusy={save.isPending}
          >
            {roleSet ? "Save changes" : "Create role set"}
          </Button>
        </div>
      </form>
    </Dialog>
  );
}
