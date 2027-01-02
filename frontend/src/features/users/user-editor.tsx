"use client";

import { KeyRound } from "lucide-react";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { ConfirmDialog } from "@/components/ui/confirm-dialog";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { PageHeader } from "@/components/ui/page-header";
import { useCan, useCurrentUser } from "@/features/auth/current-user-provider";
import { useRoleSets } from "@/features/role-sets/use-role-sets";
import { useRoles } from "@/features/roles/use-roles";
import { useTeams } from "@/features/teams/use-teams";

import { TemporaryPasswordDialog } from "./temporary-password-dialog";
import { useResetUserPassword } from "./use-reset-user-password";
import { useUpdateUser } from "./use-update-user";
import { useUser } from "./use-users";
import { UserForm } from "./user-form";

/** Page body for opening an existing user. */
export function UserEditor({ id }: { id: string }) {
  const router = useRouter();
  const isOwnAccount = useCurrentUser().id === id;
  const canEdit = useCan("users.edit");
  const canReset = useCan("users.reset_password");
  const user = useUser(id);
  const roles = useRoles();
  const roleSets = useRoleSets();
  const teams = useTeams();
  const update = useUpdateUser(id);
  const reset = useResetUserPassword(id);
  const [isConfirming, setIsConfirming] = useState(false);
  const loadError = user.error ?? roles.error ?? roleSets.error ?? teams.error;

  return (
    <>
      <PageHeader
        title={user.data?.full_name ?? "User"}
        description={user.data?.email}
        actions={
          canReset &&
          !isOwnAccount &&
          user.data && (
            <Button
              icon={KeyRound}
              onClick={() => {
                reset.reset();
                setIsConfirming(true);
              }}
            >
              Reset password
            </Button>
          )
        }
      />
      <ErrorAlert error={loadError} />
      {user.data && roles.data && roleSets.data && teams.data ? (
        <UserForm
          user={user.data}
          roles={roles.data}
          roleSets={roleSets.data}
          teams={teams.data}
          isReadOnly={!canEdit}
          isOwnAccount={isOwnAccount}
          isBusy={update.isPending}
          error={update.error}
          onSubmit={(details) =>
            update.mutate(details, {
              onSuccess: () => {
                // Refreshes the name in the top bar if this is one's own account.
                router.refresh();
                router.push("/operations/users");
              },
            })
          }
        />
      ) : (
        !loadError && <Loading />
      )}
      {isConfirming && user.data && (
        <ConfirmDialog
          title="Reset this password?"
          confirmLabel="Reset password"
          isBusy={reset.isPending}
          error={reset.error}
          onClose={() => setIsConfirming(false)}
          onConfirm={() =>
            reset.mutate(undefined, { onSuccess: () => setIsConfirming(false) })
          }
        >
          <p>
            {user.data.full_name} is logged out everywhere and gets a temporary
            password, which you pass on.
          </p>
        </ConfirmDialog>
      )}
      {reset.data && user.data && (
        <TemporaryPasswordDialog
          email={user.data.email}
          password={reset.data.temporary_password}
          onClose={() => reset.reset()}
        />
      )}
    </>
  );
}
