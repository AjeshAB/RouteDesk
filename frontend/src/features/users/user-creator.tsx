"use client";

import { useRouter } from "next/navigation";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { PageHeader } from "@/components/ui/page-header";
import { useRoleSets } from "@/features/role-sets/use-role-sets";
import { useRoles } from "@/features/roles/use-roles";

import { TemporaryPasswordDialog } from "./temporary-password-dialog";
import { useCreateUser } from "./use-create-user";
import { UserForm } from "./user-form";

/** Page body for adding a user. */
export function UserCreator() {
  const router = useRouter();
  const roles = useRoles();
  const roleSets = useRoleSets();
  const create = useCreateUser();
  const loadError = roles.error ?? roleSets.error;

  return (
    <>
      <PageHeader
        title="New user"
        description="They get a temporary password, which you pass on."
      />
      <ErrorAlert error={loadError} />
      {roles.data && roleSets.data ? (
        <UserForm
          roles={roles.data}
          roleSets={roleSets.data}
          isBusy={create.isPending}
          error={create.error}
          onSubmit={(details) => create.mutate(details)}
        />
      ) : (
        !loadError && <Loading />
      )}
      {create.data && (
        <TemporaryPasswordDialog
          email={create.data.user.email}
          password={create.data.temporary_password}
          onClose={() => router.push("/operations/users")}
        />
      )}
    </>
  );
}
