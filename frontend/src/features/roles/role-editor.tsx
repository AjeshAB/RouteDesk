"use client";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { PageHeader } from "@/components/ui/page-header";
import { useModules } from "@/features/access/use-modules";
import { useCan } from "@/features/auth/current-user-provider";

import { RoleForm } from "./role-form";
import { useRole } from "./use-roles";

/** Page body for creating a role, optionally starting from a copy. */
export function RoleCreator({ copyFromId }: { copyFromId?: string }) {
  const modules = useModules();
  const source = useRole(copyFromId);
  const error = modules.error ?? source.error;

  return (
    <>
      <PageHeader title="New role" />
      <ErrorAlert error={error} />
      {/* The form copies its starting values once, so everything must be here. */}
      {modules.data && (!copyFromId || source.data) ? (
        <RoleForm mode="create" modules={modules.data} source={source.data} />
      ) : (
        !error && <Loading />
      )}
    </>
  );
}

/** Page body for opening an existing role. */
export function RoleEditor({ id }: { id: string }) {
  const modules = useModules();
  const role = useRole(id);
  const canEdit = useCan("roles.edit");
  const error = modules.error ?? role.error;

  return (
    <>
      <PageHeader
        title={role.data?.name ?? "Role"}
        description={
          role.data?.is_protected
            ? "Admin always has every permission and cannot be changed, so nobody can lock the whole team out."
            : undefined
        }
      />
      <ErrorAlert error={error} />
      {modules.data && role.data ? (
        <RoleForm
          mode="edit"
          modules={modules.data}
          source={role.data}
          isReadOnly={!canEdit || role.data.is_protected}
        />
      ) : (
        !error && <Loading />
      )}
    </>
  );
}
