"use client";

import { LogIn } from "lucide-react";
import Link from "next/link";
import { useState, type FormEvent } from "react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Field } from "@/components/ui/field";
import { PasswordInput } from "@/components/ui/password-input";
import { TextInput } from "@/components/ui/text-input";

import { useLogin } from "./use-login";

/** Email and password, the one way in for customers and staff. */
export function LoginForm() {
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const login = useLogin();

  function submit(event: FormEvent) {
    event.preventDefault();
    login.mutate({ email, password });
  }

  return (
    <form onSubmit={submit} className="flex flex-col gap-4">
      <ErrorAlert error={login.error} />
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
      <Field label="Password">
        {(control) => (
          <PasswordInput
            {...control}
            autoComplete="current-password"
            required
            value={password}
            onChange={(event) => setPassword(event.target.value)}
          />
        )}
      </Field>
      {/* Stays busy after success, while the portal loads. */}
      <Button
        icon={LogIn}
        type="submit"
        look="primary"
        isBusy={login.isPending || login.isSuccess}
      >
        Log in
      </Button>
      <Link
        href="/forgot-password"
        className="text-brand self-center py-2 font-medium underline-offset-4 hover:underline"
      >
        Forgot your password?
      </Link>
    </form>
  );
}
