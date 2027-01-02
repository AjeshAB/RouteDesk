"use client";

import { KeyRound, LogOut, RefreshCw, ShieldOff, X } from "lucide-react";
import { useState } from "react";

import { Badge } from "@/components/ui/badge";
import { Button, ButtonLink } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { useLogout } from "@/features/auth/use-logout";
import { plural } from "@/lib/format/plural";

import { BackupCodes } from "./backup-codes";
import { PasswordAndCodeForm } from "./password-and-code-form";
import { TwoFactorSetup } from "./two-factor-setup";
import {
  useReplaceBackupCodes,
  useTurnOffTwoFactor,
  useTwoFactorStatus,
} from "./use-two-factor";

/** The change that the person is making, if any. */
type Change = "none" | "backup-codes" | "turn-off";

/**
 * Two-step sign-in for one's own account: setting it up, new backup codes and
 * turning it off.
 *
 * `isRequired` is for people whose role needs it and who have not set it up.
 * They cannot go anywhere else yet, so they get "Log out" instead of "Back".
 */
export function TwoFactorSettings({ isRequired }: { isRequired: boolean }) {
  const status = useTwoFactorStatus();
  const replace = useReplaceBackupCodes();
  const turnOff = useTurnOffTwoFactor();
  const logout = useLogout();
  const [change, setChange] = useState<Change>("none");

  const leave = isRequired ? (
    <Button
      icon={LogOut}
      look="quiet"
      isBusy={logout.isPending}
      onClick={() => logout.mutate()}
    >
      Log out
    </Button>
  ) : (
    <ButtonLink icon={X} look="quiet" href="/">
      Back
    </ButtonLink>
  );

  if (status.isPending) return <Loading />;
  if (status.error) return <ErrorAlert error={status.error} />;

  if (!status.data.is_enabled) {
    return (
      <div className="flex flex-col gap-4">
        <TwoFactorSetup />
        {leave}
      </div>
    );
  }

  if (replace.data) {
    return (
      <div className="flex flex-col gap-4">
        <BackupCodes codes={replace.data.backup_codes} />
        <Button look="primary" onClick={() => replace.reset()}>
          I saved my codes
        </Button>
      </div>
    );
  }

  if (change === "backup-codes") {
    return (
      <PasswordAndCodeForm
        explanation="Your old backup codes stop working, used or not."
        submitLabel="Get new backup codes"
        submitIcon={RefreshCw}
        isBusy={replace.isPending}
        error={replace.error}
        onSubmit={(body) => replace.mutate(body)}
        onCancel={() => {
          replace.reset();
          setChange("none");
        }}
      />
    );
  }

  if (change === "turn-off") {
    return (
      <PasswordAndCodeForm
        explanation="You will log in with your password alone. Your app and backup codes stop working."
        submitLabel="Turn off"
        submitIcon={ShieldOff}
        look="danger"
        isBusy={turnOff.isPending}
        error={turnOff.error}
        onSubmit={(body) =>
          turnOff.mutate(body, { onSuccess: () => setChange("none") })
        }
        onCancel={() => {
          turnOff.reset();
          setChange("none");
        }}
      />
    );
  }

  const { backup_codes_left, is_required } = status.data;
  return (
    <div className="flex flex-col gap-4">
      <div className="flex flex-wrap items-center gap-2">
        <Badge tone="good">On</Badge>
        <span>{plural(backup_codes_left, "backup code")} left.</span>
      </div>
      {is_required && (
        <p className="text-ink-muted">
          Your role needs two-step sign-in, so it stays on.
        </p>
      )}
      <Button icon={KeyRound} onClick={() => setChange("backup-codes")}>
        Get new backup codes
      </Button>
      {!is_required && (
        <Button icon={ShieldOff} onClick={() => setChange("turn-off")}>
          Turn off
        </Button>
      )}
      {leave}
    </div>
  );
}
