"use client";

import { ArrowLeft, LogIn } from "lucide-react";
import { useState, type FormEvent } from "react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Field } from "@/components/ui/field";
import { ApiError } from "@/lib/api/api-error";

import { SignInCodeInput } from "./sign-in-code-input";
import { useLoginCode } from "./use-login-code";

interface LoginCodeFormProps {
  /** Back to the password, also when the wait for the code has run out. */
  onRestart: (error?: ApiError) => void;
}

/** The second step of logging in: the code from the authenticator app. */
export function LoginCodeForm({ onRestart }: LoginCodeFormProps) {
  const [code, setCode] = useState("");
  const [isBackupCode, setIsBackupCode] = useState(false);
  const send = useLoginCode();

  function submit(event: FormEvent) {
    event.preventDefault();
    send.mutate(code, {
      onError: (error) => {
        const apiError = ApiError.from(error);
        if (apiError.code === "login_expired") onRestart(apiError);
      },
    });
  }

  const error = send.error ? ApiError.from(send.error) : null;
  return (
    <form onSubmit={submit} className="flex flex-col gap-4">
      <p className="text-ink-soft">
        {isBackupCode
          ? "Enter one of the backup codes that you saved. Each one works once."
          : "Open your authenticator app and enter the 6-digit code for RouteDesk."}
      </p>
      <ErrorAlert error={error?.fields.code ? null : error} />
      <Field
        label={isBackupCode ? "Backup code" : "Code"}
        error={error?.fields.code}
      >
        {(control) => (
          <SignInCodeInput
            key={isBackupCode ? "backup" : "app"}
            control={control}
            value={code}
            isBackupCode={isBackupCode}
            autoFocus
            onChange={setCode}
          />
        )}
      </Field>
      {/* Stays busy after success, while the portal loads. */}
      <Button
        icon={LogIn}
        type="submit"
        look="primary"
        isBusy={send.isPending || send.isSuccess}
      >
        Log in
      </Button>
      <Button
        look="quiet"
        onClick={() => {
          setIsBackupCode(!isBackupCode);
          setCode("");
          send.reset();
        }}
      >
        {isBackupCode ? "Use the code from my app" : "Use a backup code"}
      </Button>
      <Button icon={ArrowLeft} look="quiet" onClick={() => onRestart()}>
        Back to email and password
      </Button>
    </form>
  );
}
