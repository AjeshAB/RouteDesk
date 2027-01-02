"use client";

import { ArrowLeft, Plus, Save, X } from "lucide-react";
import { useRouter } from "next/navigation";
import { useState, type FormEvent } from "react";

import { Alert } from "@/components/ui/alert";
import { Button, ButtonLink } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Field } from "@/components/ui/field";
import { Panel } from "@/components/ui/panel";
import { Select } from "@/components/ui/select";
import { TextInput } from "@/components/ui/text-input";
import { useCurrentUser } from "@/features/auth/current-user-provider";
import { ApiError } from "@/lib/api/api-error";
import type { ModuleResponse, Portal, RoleResponse } from "@/lib/api/generated";

import { PermissionMatrix } from "./permission-matrix";
import { modulesForPortal, type Selection } from "./permission-selection";
import { useSaveRole } from "./use-save-role";

/** The portals, as entries of a drop-down list. */
const PORTALS = [
  { value: "operations", label: "Operations" },
  { value: "customer", label: "Customer" },
];

interface RoleFormProps {
  modules: ModuleResponse[];
  /** The role to change, or to copy from. */
  source?: RoleResponse;
  /** `edit` changes `source`; `create` starts a new role, copying `source` if given. */
  mode: "create" | "edit";
  isReadOnly?: boolean;
}

/** Name, portal and permissions of a role. */
export function RoleForm({
  modules,
  source,
  mode,
  isReadOnly = false,
}: RoleFormProps) {
  const router = useRouter();
  const user = useCurrentUser();
  const save = useSaveRole(mode === "edit" ? source?.id : undefined);

  const [name, setName] = useState(
    mode === "create" && source ? `${source.name} copy` : (source?.name ?? ""),
  );
  const [description, setDescription] = useState(source?.description ?? "");
  const [portal, setPortal] = useState<Portal>(source?.portal ?? "operations");
  const [selection, setSelection] = useState<Selection>(() => {
    // Admin's list includes customer-only permissions that a copy cannot hold.
    const available = permissionsOf(
      modulesForPortal(modules, source?.portal ?? "operations"),
    );
    return new Set(source?.permissions.filter((key) => available.has(key)));
  });

  const visibleModules = modulesForPortal(modules, portal);
  const customerOnly = new Set(
    modules
      .flatMap((module) => module.actions)
      .filter((action) => action.audience === "customer")
      .map((action) => action.permission),
  );
  // Mirrors the API: people can only hand out access that they have themselves.
  // Customer-only permissions are exempt, because no staff member holds them.
  const canGrant = (permission: string) =>
    user.permissions.includes(permission) || customerOnly.has(permission);
  const hasLockedBoxes = visibleModules.some((module) =>
    module.actions.some((action) => !canGrant(action.permission)),
  );

  function changePortal(next: Portal) {
    const available = permissionsOf(modulesForPortal(modules, next));
    setPortal(next);
    setSelection(new Set([...selection].filter((key) => available.has(key))));
  }

  function submit(event: FormEvent) {
    event.preventDefault();
    save.mutate(
      { name, description, portal, permissions: [...selection] },
      { onSuccess: () => router.push("/operations/roles") },
    );
  }

  const error = save.error ? ApiError.from(save.error) : null;
  return (
    <form onSubmit={submit} className="flex flex-col gap-4">
      <Panel title="Details">
        <div className="grid gap-4 md:grid-cols-3">
          <Field label="Name" error={error?.fields.name}>
            {(control) => (
              <TextInput
                {...control}
                required
                maxLength={60}
                disabled={isReadOnly}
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
                disabled={isReadOnly}
                value={description}
                onChange={(event) => setDescription(event.target.value)}
              />
            )}
          </Field>
          <Field
            label="Portal"
            hint={
              mode === "edit"
                ? "Fixed for an existing role. Copy it to use the other portal."
                : "Where people with this role land after login."
            }
          >
            {(control) => (
              <Select
                {...control}
                disabled={isReadOnly || mode === "edit"}
                value={portal}
                onChange={(next) => changePortal(next as Portal)}
                options={PORTALS}
              />
            )}
          </Field>
        </div>
      </Panel>

      <Panel
        title="Permissions"
        description="Choose what this role allows in each module. Changes apply to everyone with the role straight away."
      >
        {error?.fields.permissions && (
          <Alert tone="bad">{error.fields.permissions}</Alert>
        )}
        {!isReadOnly && hasLockedBoxes && (
          <Alert tone="warn">
            Some boxes are locked, because you can only give access that you
            have yourself.
          </Alert>
        )}
        <PermissionMatrix
          modules={visibleModules}
          selection={selection}
          isReadOnly={isReadOnly}
          canGrant={canGrant}
          onChange={setSelection}
        />
      </Panel>

      <ErrorAlert error={error} />
      <div className="rounded-control border-line bg-panel sticky bottom-3 z-10 flex justify-end gap-2 border p-2 shadow-md">
        <ButtonLink href="/operations/roles" icon={isReadOnly ? ArrowLeft : X}>
          {isReadOnly ? "Back to roles" : "Cancel"}
        </ButtonLink>
        {!isReadOnly && (
          <Button
            type="submit"
            look="primary"
            icon={mode === "edit" ? Save : Plus}
            isBusy={save.isPending}
          >
            {mode === "edit" ? "Save changes" : "Create role"}
          </Button>
        )}
      </div>
    </form>
  );
}

function permissionsOf(modules: ModuleResponse[]): Set<string> {
  return new Set(
    modules.flatMap((module) => module.actions.map((item) => item.permission)),
  );
}
