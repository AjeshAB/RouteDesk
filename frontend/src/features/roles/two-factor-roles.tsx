"use client";

import { Checkbox } from "@/components/ui/checkbox";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import { useCan } from "@/features/auth/current-user-provider";
import { plural } from "@/lib/format/plural";

import { useRequireTwoFactor } from "./use-require-two-factor";
import { useRoles } from "./use-roles";

/**
 * The roles whose people must sign in with a code from an app. Those who have
 * not set it up are asked to straight away, before anything else.
 */
export function TwoFactorRoles() {
  const roles = useRoles();
  const change = useRequireTwoFactor();
  const canEdit = useCan("roles.edit");

  return (
    <Panel
      title="Two-step sign-in"
      description="People with a ticked role must give a code from an authenticator app after their password. Those who have not set it up are asked to at once."
    >
      {roles.isPending && <Loading />}
      <ErrorAlert error={roles.error ?? change.error} />
      {roles.data && (
        <div className="flex flex-col">
          {roles.data.map((role) => (
            <Checkbox
              key={role.id}
              label={<span className="font-semibold">{role.name}</span>}
              description={`${role.portal === "customer" ? "Customer portal" : "Operations"}, ${plural(role.user_count, "user")}`}
              isChecked={role.requires_two_factor}
              isDisabled={!canEdit || change.isPending}
              onChange={(isRequired) =>
                change.mutate({ id: role.id, isRequired })
              }
            />
          ))}
        </div>
      )}
    </Panel>
  );
}
