"use client";

import { X, type LucideIcon } from "lucide-react";
import { useState, type FormEvent } from "react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Field } from "@/components/ui/field";
import { PasswordInput } from "@/components/ui/password-input";
import { SignInCodeInput } from "@/features/auth/sign-in-code-input";
import type { PasswordAndCodeRequest } from "@/lib/api/generated";
import { ApiError } from "@/lib/api/api-error";

interface PasswordAndCodeFormProps {
  /** What the form is for, shown above the fields. */
  explanation: string;
  submitLabel: string;
  submitIcon: LucideIcon;
  look?: "primary" | "danger";
  isBusy: boolean;
  error: unknown;
  onSubmit: (body: PasswordAndCodeRequest) => void;
  onCancel: () => void;
}

/** Asks for the password and a code again, before a change to sign-in. */
export function PasswordAndCodeForm({
  explanation,
  submitLabel,
  submitIcon,
  look = "primary",
  isBusy,
  error,
  onSubmit,
  onCancel,
}: PasswordAndCodeFormProps) {
  const [password, setPassword] = useState("");
  const [code, setCode] = useState("");

  function submit(event: FormEvent) {
    event.preventDefault();
    onSubmit({ password, code });
  }

  const apiError = error ? ApiError.from(error) : null;
  const hasFieldError = Boolean(
    apiError?.fields.password ?? apiError?.fields.code,
  );
  return (
    <form onSubmit={submit} className="flex flex-col gap-4">
      <p>{explanation}</p>
      <ErrorAlert error={hasFieldError ? null : apiError} />
      <Field label="Password" error={apiError?.fields.password}>
        {(control) => (
          <PasswordInput
            {...control}
            autoComplete="current-password"
            required
            autoFocus
            value={password}
            onChange={(event) => setPassword(event.target.value)}
          />
        )}
      </Field>
      <Field
        label="Code"
        hint="From your app, or one of your backup codes."
        error={apiError?.fields.code}
      >
        {(control) => (
          <SignInCodeInput
            control={control}
            value={code}
            isBackupCode
            onChange={setCode}
          />
        )}
      </Field>
      <Button icon={submitIcon} type="submit" look={look} isBusy={isBusy}>
        {submitLabel}
      </Button>
      <Button icon={X} look="quiet" onClick={onCancel}>
        Cancel
      </Button>
    </form>
  );
}
