"use client";

import { Pencil, Plus, Trash2 } from "lucide-react";
import { useState } from "react";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { ConfirmDialog } from "@/components/ui/confirm-dialog";
import { DataTable, type Column } from "@/components/ui/data-table";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import { useCan } from "@/features/auth/current-user-provider";
import { useRoles } from "@/features/roles/use-roles";
import type { RoleSet } from "@/lib/api/generated";

import { RoleSetDialog } from "./role-set-dialog";
import { useDeleteRoleSet } from "./use-delete-role-set";
import { useRoleSets } from "./use-role-sets";

/** All role sets, with what can be done to each. */
export function RoleSetList() {
  const roleSets = useRoleSets();
  const roles = useRoles();
  const remove = useDeleteRoleSet();
  const canCreate = useCan("roles.create");
  const canEdit = useCan("roles.edit");
  const canDelete = useCan("roles.delete");
  /** The set being edited, or "new". */
  const [open, setOpen] = useState<RoleSet | "new" | null>(null);
  const [toDelete, setToDelete] = useState<RoleSet | null>(null);

  const columns: Column<RoleSet>[] = [
    {
      header: "Role set",
      render: (set) => (
        <>
          <span className="font-semibold">{set.name}</span>
          <span className="text-ink-muted block text-sm">
            {set.description}
          </span>
        </>
      ),
    },
    {
      header: "Roles",
      render: (set) => (
        <span className="flex flex-wrap gap-1.5">
          {set.roles.map((role) => (
            <Badge key={role.id}>{role.name}</Badge>
          ))}
        </span>
      ),
    },
    {
      header: "Actions",
      render: (set) => (
        <span className="flex gap-1">
          {canEdit && (
            <Button
              icon={Pencil}
              look="quiet"
              aria-label={`Edit ${set.name}`}
              onClick={() => setOpen(set)}
            >
              Edit
            </Button>
          )}
          {canDelete && (
            <Button
              icon={Trash2}
              look="quiet"
              aria-label={`Delete ${set.name}`}
              onClick={() => {
                remove.reset();
                setToDelete(set);
              }}
            >
              Delete
            </Button>
          )}
        </span>
      ),
    },
  ];

  return (
    <Panel
      title="Role sets"
      description="Bundles of roles that you can give to a user in one step."
    >
      {roleSets.isPending && <Loading />}
      <ErrorAlert error={roleSets.error ?? roles.error} />
      {roleSets.data && (
        <DataTable
          caption="Role sets"
          columns={columns}
          rows={roleSets.data}
          rowKey={(set) => set.id}
          emptyMessage="There are no role sets yet."
        />
      )}
      {canCreate && (
        <div>
          <Button
            icon={Plus}
            disabled={!roles.data}
            onClick={() => setOpen("new")}
          >
            New role set
          </Button>
        </div>
      )}
      {open && roles.data && (
        <RoleSetDialog
          roles={roles.data}
          roleSet={open === "new" ? undefined : open}
          onClose={() => setOpen(null)}
        />
      )}
      {toDelete && (
        <ConfirmDialog
          title={`Delete ${toDelete.name}?`}
          confirmLabel="Delete role set"
          isBusy={remove.isPending}
          error={remove.error}
          onClose={() => setToDelete(null)}
          onConfirm={() =>
            remove.mutate(toDelete.id, { onSuccess: () => setToDelete(null) })
          }
        >
          <p>
            People who were given these roles keep them. Only the bundle is
            removed.
          </p>
        </ConfirmDialog>
      )}
    </Panel>
  );
}
