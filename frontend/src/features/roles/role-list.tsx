"use client";

import { Copy, Trash2 } from "lucide-react";
import Link from "next/link";
import { useState } from "react";

import { Badge } from "@/components/ui/badge";
import { Button, ButtonLink } from "@/components/ui/button";
import { ConfirmDialog } from "@/components/ui/confirm-dialog";
import { DataTable, type Column } from "@/components/ui/data-table";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import { useCan } from "@/features/auth/current-user-provider";
import type { RoleResponse } from "@/lib/api/generated";
import { plural } from "@/lib/format/plural";

import { useDeleteRole } from "./use-delete-role";
import { useRoles } from "./use-roles";

/** All roles, with what can be done to each. */
export function RoleList() {
  const roles = useRoles();
  const remove = useDeleteRole();
  const canCreate = useCan("roles.create");
  const canDelete = useCan("roles.delete");
  const [toDelete, setToDelete] = useState<RoleResponse | null>(null);

  const columns: Column<RoleResponse>[] = [
    {
      header: "Role",
      render: (role) => (
        <>
          <Link
            href={`/operations/roles/${role.id}`}
            className="text-brand font-semibold underline-offset-4 hover:underline"
          >
            {role.name}
          </Link>
          <span className="text-ink-muted block text-sm">
            {role.description}
          </span>
        </>
      ),
    },
    {
      header: "Portal",
      render: (role) => (
        <Badge tone={role.portal === "customer" ? "info" : "neutral"}>
          {role.portal === "customer" ? "Customer" : "Operations"}
        </Badge>
      ),
    },
    {
      header: "Permissions",
      render: (role) => (role.is_protected ? "All" : role.permissions.length),
    },
    { header: "Users", render: (role) => role.user_count },
    {
      header: "Actions",
      render: (role) => (
        <span className="flex gap-1">
          {canCreate && (
            <ButtonLink
              icon={Copy}
              look="quiet"
              href={`/operations/roles/new?copy=${role.id}`}
              aria-label={`Copy ${role.name}`}
            >
              Copy
            </ButtonLink>
          )}
          {canDelete && !role.is_protected && (
            <Button
              icon={Trash2}
              look="quiet"
              aria-label={`Delete ${role.name}`}
              disabled={role.user_count > 0}
              title={
                role.user_count > 0
                  ? `${plural(role.user_count, "user")} still have this role`
                  : undefined
              }
              onClick={() => {
                remove.reset();
                setToDelete(role);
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
    <Panel title="Roles">
      {roles.isPending && <Loading />}
      <ErrorAlert error={roles.error} />
      {roles.data && (
        <DataTable
          caption="Roles"
          columns={columns}
          rows={roles.data}
          rowKey={(role) => role.id}
          emptyMessage="There are no roles yet."
        />
      )}
      {toDelete && (
        <ConfirmDialog
          title={`Delete ${toDelete.name}?`}
          confirmLabel="Delete role"
          isBusy={remove.isPending}
          error={remove.error}
          onClose={() => setToDelete(null)}
          onConfirm={() =>
            remove.mutate(toDelete.id, { onSuccess: () => setToDelete(null) })
          }
        >
          <p>
            The role is removed for good, also from any role sets it is in.
            Nobody holds it at the moment.
          </p>
        </ConfirmDialog>
      )}
    </Panel>
  );
}
