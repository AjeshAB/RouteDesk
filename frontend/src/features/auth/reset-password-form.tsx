"use client";

import { KeyRound, LogIn, Mail } from "lucide-react";
import { useState, useSyncExternalStore, type FormEvent } from "react";

import { Alert } from "@/components/ui/alert";
import { Button, ButtonLink } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { ApiError } from "@/lib/api/api-error";

import { NewPasswordFields } from "./new-password-fields";
import { useResetPassword } from "./use-reset-password";

/** Tells React when the part after `#` changes. */
function subscribeToHash(onChange: () => void) {
  window.addEventListener("hashchange", onChange);
  return () => window.removeEventListener("hashchange", onChange);
}

/** The secret from the link, or null while the page is still loading. */
function useLinkToken(): string | null {
  const hash = useSyncExternalStore(
    subscribeToHash,
    () => window.location.hash,
    () => null,
  );
  return hash === null
    ? null
    : (new URLSearchParams(hash.slice(1)).get("token") ?? "");
}

/** Sets a new password for someone who followed a reset link. */
export function ResetPasswordForm() {
  const token = useLinkToken();
  const [password, setPassword] = useState("");
  const [repeated, setRepeated] = useState("");
  const reset = useResetPassword();

  if (token === "") {
    return (
      <div className="flex flex-col gap-4">
        <Alert tone="bad">
          This link is incomplete. Please ask for a new one.
        </Alert>
        <ButtonLink icon={Mail} href="/forgot-password">
          Ask for a new link
        </ButtonLink>
      </div>
    );
  }
  if (reset.isSuccess) {
    return (
      <div className="flex flex-col gap-4">
        <Alert tone="good">
          Your password is changed, and all your devices are logged out.
        </Alert>
        <ButtonLink icon={LogIn} look="primary" href="/login">
          Log in
        </ButtonLink>
      </div>
    );
  }

  function submit(event: FormEvent) {
    event.preventDefault();
    if (token && password === repeated) {
      reset.mutate({ token, new_password: password });
    }
  }

  const error = reset.error ? ApiError.from(reset.error) : null;
  return (
    <form onSubmit={submit} className="flex flex-col gap-4">
      <ErrorAlert error={error} />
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
        isBusy={reset.isPending || !token}
      >
        Set new password
      </Button>
      {error?.code === "conflict" && (
        <ButtonLink icon={Mail} href="/forgot-password">
          Ask for a new link
        </ButtonLink>
      )}
    </form>
  );
}
