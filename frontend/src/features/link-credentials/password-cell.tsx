"use client";

import { Eye, EyeOff } from "lucide-react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { useCan } from "@/features/auth/current-user-provider";
import type { Credential } from "@/lib/api/generated";

import { CREDENTIAL_KINDS } from "./credential-kinds";
import { useRevealedPassword } from "./use-revealed-password";

/** A stored password, hidden until someone with access asks for it. */
export function PasswordCell({ credential }: { credential: Credential }) {
  const canReveal = useCan(CREDENTIAL_KINDS[credential.kind].permission);
  const { password, error, isPending, show, hide } = useRevealedPassword(
    credential.id,
  );
  if (!credential.has_password) {
    return <span className="text-ink-muted">Not stored</span>;
  }
  const isShown = password !== undefined;
  const Icon = isShown ? EyeOff : Eye;
  return (
    <div className="flex flex-wrap items-center gap-2">
      <code className="break-all whitespace-pre-wrap">
        {isShown ? password : "••••••••"}
      </code>
      {canReveal && (
        <Button
          look="quiet"
          isBusy={isPending}
          aria-label={`${isShown ? "Hide" : "Show"} password of ${credential.name}`}
          onClick={isShown ? hide : show}
        >
          <Icon size={18} aria-hidden />
          {isShown ? "Hide" : "Show"}
        </Button>
      )}
      <ErrorAlert error={error} />
    </div>
  );
}
