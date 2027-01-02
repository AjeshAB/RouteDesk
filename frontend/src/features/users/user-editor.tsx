"use client";

import { KeyRound, ShieldOff } from "lucide-react";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Badge } from "@/components/ui/badge";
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
import { useResetUserTwoFactor } from "./use-reset-user-two-factor";
import { useUpdateUser } from "./use-update-user";
import { useUser } from "./use-users";
import { UserForm } from "./user-form";

/** Page body for opening an existing user. */
export function UserEditor({ id }: { id: string }) {
  const router = useRouter();
  const isOwnAccount = useCurrentUser().id === id;
  const canEdit = useCan("users.edit");
  const canReset = useCan("users.reset_password");
  const canResetTwoFactor = useCan("users.reset_two_factor");
  const user = useUser(id);
  const roles = useRoles();
  const roleSets = useRoleSets();
  const teams = useTeams();
  const update = useUpdateUser(id);
  const reset = useResetUserPassword(id);
  const resetTwoFactor = useResetUserTwoFactor(id);
  const [isConfirming, setIsConfirming] = useState(false);
  const [isConfirmingTwoFactor, setIsConfirmingTwoFactor] = useState(false);
  const loadError = user.error ?? roles.error ?? roleSets.error ?? teams.error;

  return (
    <>
      <PageHeader
        title={user.data?.full_name ?? "User"}
        description={user.data?.email}
        actions={
          !isOwnAccount &&
          user.data && (
            <>
              <span className="self-center">
                {user.data.two_factor_enabled ? (
                  <Badge tone="good">Two-step sign-in on</Badge>
                ) : (
                  user.data.two_factor_required && (
                    <Badge tone="warn">Two-step sign-in not set up</Badge>
                  )
                )}
              </span>
              {canResetTwoFactor && user.data.two_factor_enabled && (
                <Button
                  icon={ShieldOff}
                  onClick={() => {
                    resetTwoFactor.reset();
                    setIsConfirmingTwoFactor(true);
                  }}
                >
                  Reset two-step sign-in
                </Button>
              )}
              {canReset && (
                <Button
                  icon={KeyRound}
                  onClick={() => {
                    reset.reset();
                    setIsConfirming(true);
                  }}
                >
                  Reset password
                </Button>
              )}
            </>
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
      {isConfirmingTwoFactor && user.data && (
        <ConfirmDialog
          title="Reset two-step sign-in?"
          confirmLabel="Reset two-step sign-in"
          isBusy={resetTwoFactor.isPending}
          error={resetTwoFactor.error}
          onClose={() => setIsConfirmingTwoFactor(false)}
          onConfirm={() =>
            resetTwoFactor.mutate(undefined, {
              onSuccess: () => setIsConfirmingTwoFactor(false),
            })
          }
        >
          <p>
            {user.data.full_name} is logged out everywhere and can log in with
            their password alone. Do this when they lost their phone, after
            checking that the request really comes from them.
            {user.data.two_factor_required &&
              " Their role needs two-step sign-in, so they set it up again at their next login."}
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
