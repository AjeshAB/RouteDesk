"use client";

import { ArrowRight, Check, Smartphone } from "lucide-react";
import Image from "next/image";
import { useState, type FormEvent } from "react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Field } from "@/components/ui/field";
import { SignInCodeInput } from "@/features/auth/sign-in-code-input";
import { ApiError } from "@/lib/api/api-error";
import { loadPage } from "@/lib/load-page";

import { BackupCodes } from "./backup-codes";
import {
  useConfirmTwoFactorSetup,
  useStartTwoFactorSetup,
} from "./use-two-factor";

/** Groups the secret in fours, as apps show it, so it is easier to type. */
function groupInFours(secret: string): string {
  return secret.replace(/(.{4})(?=.)/g, "$1 ");
}

/**
 * Sets up an authenticator app in three steps: start, scan the QR code and
 * type its first code, then keep the backup codes.
 */
export function TwoFactorSetup() {
  const start = useStartTwoFactorSetup();
  const confirm = useConfirmTwoFactorSetup();
  const [code, setCode] = useState("");

  if (confirm.data) {
    return (
      <div className="flex flex-col gap-4">
        <p className="font-semibold">
          Two-step sign-in is on. Your other devices were logged out.
        </p>
        <BackupCodes codes={confirm.data.backup_codes} />
        <Button
          icon={Check}
          look="primary"
          // A full page load, because the person's access may be different now.
          onClick={() => loadPage("/")}
        >
          I saved my codes
        </Button>
      </div>
    );
  }

  if (!start.data) {
    return (
      <div className="flex flex-col gap-4">
        <p>
          After your password, RouteDesk will ask for a code from an
          authenticator app on your phone, such as Google Authenticator,
          Microsoft Authenticator, Authy or 1Password. Nobody can log in with
          your password alone.
        </p>
        <ErrorAlert error={start.error} />
        <Button
          icon={Smartphone}
          look="primary"
          isBusy={start.isPending}
          onClick={() => start.mutate()}
        >
          Set up an app
        </Button>
      </div>
    );
  }

  function submit(event: FormEvent) {
    event.preventDefault();
    confirm.mutate(code);
  }

  const setup = start.data;
  const error = confirm.error ? ApiError.from(confirm.error) : null;
  return (
    <form onSubmit={submit} className="flex flex-col gap-4">
      <p>
        Scan this QR code with your authenticator app. On this phone, tap{" "}
        <a href={setup.setup_address} className="text-brand underline">
          open in my app
        </a>{" "}
        instead.
      </p>
      {/* Always black on white, so cameras read it in the dark theme too. */}
      <Image
        src={`data:image/svg+xml;utf8,${encodeURIComponent(setup.qr_code_svg)}`}
        alt="QR code for your authenticator app"
        width={200}
        height={200}
        unoptimized
        className="rounded-control self-center bg-white"
      />
      <div>
        <p className="text-ink-muted text-sm">
          Or type this key into the app by hand:
        </p>
        <code className="font-mono font-semibold break-all select-all">
          {groupInFours(setup.secret)}
        </code>
      </div>
      <ErrorAlert error={error?.fields.code ? null : error} />
      <Field
        label="Code from the app"
        hint="The app shows a new 6-digit code every 30 seconds."
        error={error?.fields.code}
      >
        {(control) => (
          <SignInCodeInput control={control} value={code} onChange={setCode} />
        )}
      </Field>
      <Button
        icon={ArrowRight}
        type="submit"
        look="primary"
        isBusy={confirm.isPending}
      >
        Turn on
      </Button>
    </form>
  );
}
