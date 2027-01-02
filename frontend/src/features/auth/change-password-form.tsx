"use client";

import { KeyRound, LogOut, X } from "lucide-react";
import { useState, type FormEvent } from "react";

import { Button, ButtonLink } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Field } from "@/components/ui/field";
import { PasswordInput } from "@/components/ui/password-input";
import { ApiError } from "@/lib/api/api-error";
import { loadPage } from "@/lib/load-page";

import { NewPasswordFields } from "./new-password-fields";
import { useChangePassword } from "./use-change-password";
import { useLogout } from "./use-logout";

/**
 * Changes one's own password.
 *
 * `isRequired` is for people with a temporary password. They cannot go back,
 * so they get "Log out" instead of "Cancel".
 */
export function ChangePasswordForm({ isRequired }: { isRequired: boolean }) {
  const [current, setCurrent] = useState("");
  const [password, setPassword] = useState("");
  const [repeated, setRepeated] = useState("");
  const change = useChangePassword();
  const logout = useLogout();

  function submit(event: FormEvent) {
    event.preventDefault();
    if (password !== repeated) return;
    change.mutate(
      { current_password: current, new_password: password },
      // A full page load, because the person's access may be different now.
      { onSuccess: () => loadPage("/") },
    );
  }

  const error = change.error ? ApiError.from(change.error) : null;
  return (
    <form onSubmit={submit} className="flex flex-col gap-4">
      <ErrorAlert error={error} />
      <Field
        label={isRequired ? "Temporary password" : "Current password"}
        error={error?.fields.current_password}
      >
        {(control) => (
          <PasswordInput
            {...control}
            autoComplete="current-password"
            required
            value={current}
            onChange={(event) => setCurrent(event.target.value)}
          />
        )}
      </Field>
      <NewPasswordFields
        password={password}
        repeated={repeated}
        error={error?.fields.new_password}
        onPasswordChange={setPassword}
        onRepeatedChange={setRepeated}
      />
      <Button
        icon={KeyRound}
        type="submit"
        look="primary"
        isBusy={change.isPending || change.isSuccess}
      >
        Change password
      </Button>
      {isRequired ? (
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
          Cancel
        </ButtonLink>
      )}
    </form>
  );
}
