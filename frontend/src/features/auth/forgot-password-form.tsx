"use client";

import { ArrowLeft, Send } from "lucide-react";
import { useState, type FormEvent } from "react";

import { Alert } from "@/components/ui/alert";
import { Button, ButtonLink } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Field } from "@/components/ui/field";
import { TextInput } from "@/components/ui/text-input";

import { useForgotPassword } from "./use-forgot-password";

/** Asks for the email address to send a reset link to. */
export function ForgotPasswordForm() {
  const [email, setEmail] = useState("");
  const request = useForgotPassword();

  if (request.isSuccess) {
    return (
      <div className="flex flex-col gap-4">
        {/* Says "if", because the form must not reveal who has an account. */}
        <Alert tone="good">
          If {email} has an account, a reset link is on its way. It works for 30
          minutes.
        </Alert>
        <ButtonLink icon={ArrowLeft} href="/login">
          Back to login
        </ButtonLink>
      </div>
    );
  }

  function submit(event: FormEvent) {
    event.preventDefault();
    request.mutate(email);
  }

  return (
    <form onSubmit={submit} className="flex flex-col gap-4">
      <ErrorAlert error={request.error} />
      <Field label="Email">
        {(control) => (
          <TextInput
            {...control}
            type="email"
            autoComplete="username"
            required
            autoFocus
            value={email}
            onChange={(event) => setEmail(event.target.value)}
          />
        )}
      </Field>
      <Button
        icon={Send}
        type="submit"
        look="primary"
        isBusy={request.isPending}
      >
        Send reset link
      </Button>
      <ButtonLink icon={ArrowLeft} look="quiet" href="/login">
        Back to login
      </ButtonLink>
    </form>
  );
}
